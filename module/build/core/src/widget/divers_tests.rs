//! Tests of the « divers » widgets' parity (evidence/parite/widgets/flutterflow/51…63): their defaults as the palette
//! adds them, what a switch reveals, what is saved and read back, and the code the export writes.

use crate::core::model::{Kind, Node, Project};
use crate::editor::property::widget_specs as ws;

/// A widget as the palette adds it (its defaults and default children).
fn added(kind: Kind) -> Node {
    let mut n = Node::new(kind);
    (crate::widget::spec(kind).unwrap().new)(&mut n.props);
    n.children = (crate::widget::spec(kind).unwrap().children)();
    n
}

/// A project with `n` in its page; the page's code.
fn page_code(n: Node) -> (Project, String) {
    let mut p = Project::blank("Divers");
    p.pages[0].root.children.push(n);
    let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
    (p, code)
}

/// The project written and read back, as a save and an open do.
fn reloaded(p: &Project) -> Project { serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap() }

fn rules(p: &Project, n: &Node) -> Vec<String> {
    (crate::widget::spec(n.kind).unwrap().rules)(p, n).into_iter().map(|(_, m)| m).collect()
}

#[test]
fn language_selector_defaults_and_chevron() {
    let n = added(Kind::LanguageSelector);
    assert_eq!((ws::text(&n.props, n.kind, "icon"), ws::num(&n.props, n.kind, "gap"), ws::on(&n.props, n.kind, "hide_flags")), ("Secondary Text".into(), 8.0, true));
    let (p, code) = page_code(n.clone());
    assert!(code.contains("icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText)"), "{code}");
    // One language: the original's error.
    assert_eq!(rules(&p, &n).len(), 1);
}

#[test]
fn badge_show_and_animate_take_variables() {
    let mut n = added(Kind::Badge);
    let mut p = Project::blank("Divers");
    p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
    for key in ["show_badge", "animate"] {
        n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "flag" })).unwrap());
    }
    p.pages[0].root.children.push(n);
    let p = reloaded(&p);
    let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
    assert!(code.contains("badges.Badge(") && !code.contains("showBadge: true") && !code.contains("toAnimate: true"), "{code}");
}

#[test]
fn timer_formats_and_hundredths() {
    assert_eq!(super::timer::timer_text(61.25, "mm:ss.SS"), "01:01.25");
    assert_eq!(super::timer::timer_text(61.25, "HH:mm:ss"), "00:01:01");
    assert_eq!(super::timer::FORMATS.map(|(l, _)| l), ["hh:mm:ss", "mm:ss", "ss", "hh:mm:ss.ms", "mm:ss.ms", "ss.ms"]);
    let mut n = added(Kind::Timer);
    n.props.form_mut().timer_format = "ss.SS".into();
    let (p, code) = page_code(n);
    assert!(code.contains("format: 'ss.SS'") && code.contains("initialTime: 60000"), "{code}");
    assert_eq!(reloaded(&p).pages[0].root.children.last().unwrap().props.form().timer_format, "ss.SS");
}

#[test]
fn tooltip_direction_padding_durations_and_its_error() {
    let mut n = added(Kind::Tooltip);
    assert_eq!((ws::raw(&n.props, n.kind, "elevation"), ws::raw(&n.props, n.kind, "wait"), ws::raw(&n.props, n.kind, "show")), ("4".into(), "100".into(), "1500".into()));
    let p0 = Project::blank("Divers");
    assert_eq!(rules(&p0, &n), ["Widget Configuration: Tooltip must have a single child."]);
    n.props.spec.insert("direction".into(), "Left".into());
    n.props.spec.insert("padding".into(), "8,4,8,4".into());
    let (p, code) = page_code(n);
    assert!(code.contains("preferredDirection: AxisDirection.left") && code.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0)"), "{code}");
    assert!(code.contains("waitDuration: const Duration(milliseconds: 100)") && code.contains("showDuration: const Duration(milliseconds: 1500)"), "{code}");
    assert_eq!(super::tooltip::direction(&reloaded(&p).pages[0].root.children.last().unwrap().props), "Left");
}

#[test]
fn chart_border_tooltip_legend_and_its_error() {
    let mut n = added(Kind::Chart);
    let p0 = Project::blank("Divers");
    assert_eq!(rules(&p0, &n), ["Widget Configuration: Chart data source is not set."]);
    let row = |key: &str| ws::rows(Kind::Chart).iter().find(|r| r.key == key).copied().unwrap();
    // Show Border reveals Border Color | Border Width, Enable Tooltip its colour.
    assert!(!ws::visible(&n.props, n.kind, &row("border_color")) && !ws::visible(&n.props, n.kind, &row("tooltip_color")));
    for (key, value) in [("border", "true"), ("tooltip", "true"), ("legend_on", "true"), ("values", "1, 2, 3"), ("border_color", "Primary"), ("legend_radius", "6")] {
        n.props.spec.insert(key.into(), value.into());
    }
    assert!(ws::visible(&n.props, n.kind, &row("border_color")) && ws::visible(&n.props, n.kind, &row("tooltip_color")));
    assert!(rules(&p0, &n).is_empty());
    let (p, code) = page_code(n);
    assert!(code.contains("FlBorderData(show: true, border: Border.all(color: context.appColors.primary, width: 1.0))"), "{code}");
    assert!(code.contains("AlignmentDirectional(1.0, 1.0)") && code.contains("borderRadius: BorderRadius.circular(6.0)"), "{code}");
    assert_eq!(reloaded(&p).pages[0].root.children.last().unwrap().props.spec.get("legend_radius").map(String::as_str), Some("6"));
}

#[test]
fn drag_types_and_errors() {
    let mut drag = added(Kind::Draggable);
    let p0 = Project::blank("Divers");
    assert_eq!(rules(&p0, &drag).len(), usize::from(drag.children.is_empty()));
    drag.props.spec.insert("type".into(), "Color".into());
    drag.children.push(Node::new(Kind::Text));
    let mut target = added(Kind::DragTarget);
    assert_eq!(rules(&p0, &target).len(), usize::from(target.children.is_empty()));
    target.props.spec.insert("type".into(), "Integer".into());
    let mut p = Project::blank("Divers");
    p.pages[0].root.children.extend([drag, target]);
    let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
    assert!(code.contains("Draggable<Color>(data: null") && code.contains("DragTarget<int>("), "{code}");
    assert!(crate::editor::property::inspector::additional_supported(Kind::DragTarget));
}

#[test]
fn mouse_cursors_are_flutters() {
    let mut n = added(Kind::MouseRegion);
    n.props.spec.insert("cursor".into(), "Zoom In".into());
    let (_, code) = page_code(n);
    assert!(code.contains("cursor: SystemMouseCursors.zoomIn"), "{code}");
}

#[test]
fn sticky_header_slots_and_dynamic_children() {
    let n = added(Kind::StickyHeader);
    let names: Vec<&str> = n.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["StickyHeader Header", "StickyHeader Content"]);
    assert_eq!(n.children[1].children[0].children.len(), 5);
    assert!(crate::editor::property::inspector::dynamic_supported(Kind::StickyHeader));
    let (_, code) = page_code(n);
    assert!(code.contains("StickyHeader(") && code.contains("'List Item'"), "{code}");
}

#[test]
fn conditional_builder_has_two_errors_new() {
    let mut n = added(Kind::ConditionalBuilder);
    let p0 = Project::blank("Divers");
    assert_eq!(rules(&p0, &n).len(), 2);
    *n.props.label_mut() = "flag".into();
    n.children[0].children.push(Node::new(Kind::Text));
    assert!(rules(&p0, &n).is_empty(), "a branch's child sits in its slot");
}

#[test]
fn barcode_and_markdown_keep_their_values() {
    let mut b = added(Kind::Barcode);
    b.props.spec.insert("w".into(), "inf".into());
    b.props.spec.insert("w_unit".into(), "%".into());
    let mut m = added(Kind::Markdown);
    m.props.form_mut().selectable = false;
    let mut p = Project::blank("Divers");
    p.pages[0].root.children.extend([b, m]);
    let back = reloaded(&p);
    let kids = &back.pages[0].root.children;
    let (b, m) = (&kids[kids.len() - 2], &kids[kids.len() - 1]);
    assert_eq!((b.props.spec.get("w").map(String::as_str), b.props.spec.get("w_unit").map(String::as_str)), (Some("inf"), Some("%")));
    assert!(!m.props.form().selectable);
}
