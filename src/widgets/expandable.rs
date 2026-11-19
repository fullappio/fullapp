//! Expandable in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! An Expandable is exported as the original does (round19/code/Expandable.dart): a Container of its width, height
//! and background holding the expandable package's ExpandableNotifier, its ExpandableController kept in the page
//! state (`_ffExpandableControllers`, crate::variable_sources, Initially Expanded its initialExpanded), around an
//! ExpandablePanel: its header's text as the header (in Title Medium), an empty collapsed view, its children as the
//! expanded view (a Column), and ExpandableThemeData with Tap Header to Toggle, Tap Body to Expand / Collapse, the
//! header alignment, Has Icon, the Collapsed / Expanded Icon, Icon Size and Icon Color, each maybe its variable. Its
//! header's text is `text` (an imported Expandable takes the text of its header; its expanded view, else its collapsed
//! one, becomes its children: ff_import). The Toggle Expandable action (actions.rs) toggles the controller. Its rows
//! are spec rows (`ROWS`, drawn by right::spec_ui); Active View is the editor's only (the canvas shows that view).
//! Additional Flutter Properties go into the ExpandablePanel.

use super::panel::{Editor, PanelCtx, Row};
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{icon, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, WidgetProps};
use crate::right::spec_ui;
use crate::widget_specs::{h, head, r, F, R};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Expandable,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Expandable Properties"),
    packages: &["expandable"],
    stored: &["spec.header_style", "spec.header_size", "spec.header_bold", "spec.header_color"],
    description: "A header that shows or hides its body when tapped (the expandable package's ExpandablePanel, as the original): the header's text and its children as the expanded body. The Toggle Expandable action opens or closes it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// Its rows (right/strips/expandable), drawn by right::spec_ui after Header.
pub(crate) static ROWS: &[R] = &[
    r("Active View", "view", F::Choice(&["Collapsed", "Expanded"], "Collapsed")),
    r("Initially Expanded", "initial", F::Switch(false)),
    r("Tap Header to Toggle", "tap_header", F::Switch(true)),
    r("Tap Body to Expand", "tap_expand", F::Switch(false)),
    r("Tap Body to Collapse", "tap_collapse", F::Switch(false)),
    head("Style Properties"),
    r("", "", F::Size),
    h("Background Color", "background", F::Color("")),
    r("Header Alignment", "header_align", F::Choice(&["Center", "Start", "End"], "Center")),
    head("Icon Properties"),
    r("Has Icon", "has_icon", F::Switch(true)),
    r("Collapsed Icon", "collapsed_icon", F::Icon("expand_more")).when("has_icon"),
    r("Expanded Icon", "expanded_icon", F::Icon("expand_less")).when("has_icon"),
    h("Icon Size", "icon_size", F::Opt).when("has_icon"), h("Icon Color", "icon_color", F::Color("")).when("has_icon"),
];

const VIEWS: &[(&str, &str)] = &[("Collapsed", "collapsed"), ("Expanded", "expanded")];
const ALIGNS: &[(&str, &str)] = &[("Center", "center"), ("Start", "start"), ("End", "end")];

// `title` is ExpansionTile's: the header's text, kept in the stored `text`.
static PROPS: [PropSpec; 13] = [
    PropSpec { name: "title", label: "Header", ty: PropType::Text, optional: false, help: "the header's text (ExpandablePanel's header: Text(…) in Title Medium)", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("title", v)?; Ok(()) } },
    spec_prop!("activeView", "Active View", PropType::Choice(&["collapsed", "expanded"]), SpecValue::Choice(VIEWS), "view", None,
        "the view the editor's canvas shows; null: collapsed; not exported"),
    spec_prop!("initiallyExpanded", "Initially Expanded", PropType::Bool, SpecValue::Bool, "initial", Some("initial"),
        "open when the page shows (the controller's initialExpanded); null: false"),
    spec_prop!("tapHeaderToExpand", "Tap Header to Toggle", PropType::Bool, SpecValue::Bool, "tap_header", None, "null: true"),
    spec_prop!("tapBodyToExpand", "Tap Body to Expand", PropType::Bool, SpecValue::Bool, "tap_expand", Some("tap_expand"), "null: false"),
    spec_prop!("tapBodyToCollapse", "Tap Body to Collapse", PropType::Bool, SpecValue::Bool, "tap_collapse", None, "null: false"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"),
        "the background, open or closed (the Container's color); null or \"\": none"),
    spec_prop!("expandedAlignment", "Header Alignment", PropType::Choice(&["center", "start", "end"]), SpecValue::Choice(ALIGNS), "header_align", None,
        "the header beside its icon: ExpandablePanelHeaderAlignment.center, top or bottom; null: center"),
    spec_prop!("showTrailingIcon", "Has Icon", PropType::Bool, SpecValue::Bool, "has_icon", Some("has_icon"),
        "the arrow at the end of the header; null: true"),
    spec_prop!("expandIcon", "Collapsed Icon", PropType::Text, SpecValue::Text, "collapsed_icon", Some("collapsed_icon"),
        "the icon while collapsed, a Material icon's name; null: expand_more; a String variable on it keeps this icon"),
    spec_prop!("collapseIcon", "Expanded Icon", PropType::Text, SpecValue::Text, "expanded_icon", Some("expanded_icon"),
        "the icon while expanded, a Material icon's name; null: expand_less; a String variable on it keeps this icon"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: the package's"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"),
        "the arrow's colour, open or closed; null or \"\": the theme's"),
];

/// The Expandable Properties section (right/strips/expandable): Header ⚙ (a one-line field), then the rows.
static PANEL: [Row; 2] = [Row::Property("Header", Editor::TextLine("title")), Row::Editor(Editor::Custom(rows))];

fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// The page state's map of the Expandables' controllers (Toggle Expandable reaches one by the widget's id).
pub fn controller(id: impl std::fmt::Display) -> String {
    format!("_ffExpandableControllers['{id}']")
}

/// The header's text settings: Title Medium as a new Expandable's, else an import's (spec "header_style", "header_size",
/// "header_bold", "header_color", "weight_regular": VocoStar SettingsSupport's 16 regular grey questions in Display
/// Small); its padding (spec "header_padding").
fn header(p: &WidgetProps) -> (WidgetProps, [f32; 4]) {
    let spec = |k: &str| p.spec.get(k).map(|v| v.trim()).filter(|v| !v.is_empty());
    let mut h = crate::layout::reserved::style_props(spec("header_style").unwrap_or("Title Medium"));
    *h.text_mut() = p.text().clone();
    if let Some(size) = spec("header_size").and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0) { *h.font_size_mut() = size; }
    if spec("header_bold") == Some("true") { *h.bold_mut() = true; }
    if let Some(c) = spec("header_color") { *h.color_mut() = crate::widget_specs::decode_color(c); }
    if p.spec.contains_key("weight_regular") { h.spec.insert("weight_regular".into(), "1".into()); }
    let pad: Vec<f32> = spec("header_padding").map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    (h, if pad.len() == 4 { [pad[0], pad[1], pad[2], pad[3]] } else { [0.0; 4] })
}

/// ExpandableCodeGen as round19/code/Expandable.dart shows it, for a call written at `ind`: `Container(width, height,
/// color, child: ExpandableNotifier(controller, child: ExpandablePanel(header, collapsed, expanded, theme)))`. The
/// controller starts expanded with Initially Expanded; the header is its text (or its variable) in Title Medium; the
/// expanded view its children in a Column; the theme every setting of the panel, each maybe its variable (an icon from
/// a String variable keeps the icon set).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let icon_of = |g: &Gen, key: &str| {
        let name = ws::text(p, k, key);
        let name = if name.is_empty() { if key == "collapsed_icon" { "expand_more".to_string() } else { "expand_less".to_string() } } else { name };
        if p.bindings.contains_key(key) { g.bound_icon(p, key, &name) } else { icon(&name) }
    };
    let alignment = match ws::text(p, k, "header_align").as_str() { "Start" => "top", "End" => "bottom", _ => "center" };
    let theme = Call::new("ExpandableThemeData")
        .arg("tapHeaderToExpand", g.spec_on(p, k, "tap_header"))
        .arg("tapBodyToExpand", g.spec_on(p, k, "tap_expand"))
        .arg("tapBodyToCollapse", g.spec_on(p, k, "tap_collapse"))
        .arg("headerAlignment", format!("ExpandablePanelHeaderAlignment.{alignment}"))
        .arg("hasIcon", g.spec_on(p, k, "has_icon"))
        .arg("expandIcon", icon_of(g, "collapsed_icon"))
        .arg("collapseIcon", icon_of(g, "expanded_icon"))
        .arg_if(ws::opt(p, k, "icon_size").is_some() || p.bindings.contains_key("icon_size"), "iconSize", || format!("{:.1}", g.number(p, "icon_size", ws::opt(p, k, "icon_size").unwrap_or(0.0))))
        .arg_if(g.spec_color(p, k, "icon_color").is_some(), "iconColor", || g.spec_color(p, k, "icon_color").unwrap_or_default());
    // The Container at `ind`, the notifier at + 1, the panel at + 2, the Column at + 3.
    let expanded = Call::new("Column").arg("mainAxisSize", "MainAxisSize.min").children(g.children_block(n, ind + 3, None));
    let panel = Call::new("ExpandablePanel")
        .arg("header", {
            let (props, pad) = header(p);
            let mut text_node = n.clone();
            text_node.kind = Kind::Text;
            text_node.props = props;
            let text = format!("Text({}, style: {})", g.bound_text(p, "text", p.text()), crate::widgets::text::text_style(g, &text_node));
            if pad == [0.0; 4] { text } else { format!("Padding(padding: {}, child: {text})", crate::codegen::edge(&pad)) }
        })
        .arg("collapsed", "Container()")
        .arg_call("expanded", expanded)
        .arg_call("theme", theme);
    let notifier = Call::new("ExpandableNotifier")
        .arg("controller", format!("{} ??= ExpandableController(initialExpanded: {})", controller(n.id), g.spec_on(p, k, "initial")))
        .arg_call("child", panel);
    let (w, h, color) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height), g.spec_color(p, k, "background"));
    // A Container with nothing but its child builds only its child (`avoid_unnecessary_containers`).
    if w.is_none() && h.is_none() && color.is_none() { return notifier; }
    let mut c = Call::new("Container");
    if let Some(w) = w { c = c.arg("width", w); }
    if let Some(h) = h { c = c.arg("height", h); }
    if let Some(color) = color { c = c.arg("color", color); }
    c.arg_call("child", notifier)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `Container(width:, height:, color:) ›
/// ExpandableNotifier › ExpandablePanel` of expandable 5.0.1 (expandable.dart:540-640): a `Column(stretch, max)` of
/// the header row — `Row(cross: the header alignment)` of `Expanded(Text(…, titleMedium))` and the `ExpandableIcon`
/// (`Padding(8) › Icon(iconSize)`) — and the body, `AnimatedCrossFade`'s `Stack` (animated_cross_fade.dart:382-390)
/// of the hidden child (`Positioned(left: 0, top: 0, right: 0)`, not painted) and the shown one, each in its
/// `Align(topLeft)`: `Container()` collapsed, the children's `Column(min)` expanded.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Alignment, Axis, Edges};
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize, StackSpec};
    use crate::layout::tree::{Paint, Positioned};
    use crate::layout::{compose, reserved};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    // The header: the panel's text in Title Medium, as `Text(…, style: titleMedium)` writes it.
    let (header_props, pad) = header(p);
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let header = reserved::text(cx, &header_props, text);
    let header = if pad == [0.0; 4] { header } else {
        compose::padding(&mut cx.tree, Edges::ltrb(pad[0] as f64, pad[1] as f64, pad[2] as f64, pad[3] as f64), Some(header))
    };
    let mut row = vec![compose::expanded(&mut cx.tree, 1, header)];
    // Open or not: the header's icon shows it, and the body below.
    let open = cx.rt.vals.get(&n.id).and_then(|v| v.on).filter(|_| cx.preview()).unwrap_or_else(|| ws::on(p, k, "initial"));
    if ws::on(p, k, "has_icon") {
        let size = ws::opt(p, k, "icon_size").unwrap_or(24.0) as f64;
        // `ExpandableIcon`: the Collapsed (else Expanded) Icon, in Icon Color, else the theme's black54. Its box was
        // laid out, its glyph not drawn: the canvas showed no chevron where Flutter and FlutterFlow do (T6
        // expandable, VocoStar SettingsSupport).
        let key = if open { "expanded_icon" } else { "collapsed_icon" };
        let name = Some(ws::text(p, k, key)).filter(|v| !v.trim().is_empty()).unwrap_or_else(|| if open { "expand_less".into() } else { "expand_more".into() });
        let color = match ws::color(p, k, "icon_color") { crate::model::ColorRef::None => 0x8A00_0000, c => cx.color(&c) };
        let icon = crate::widgets::icon::icon_box(cx, &name, size, color);
        row.push(compose::padding(&mut cx.tree, Edges::all(8.0), Some(icon)));
    }
    let cross = match ws::text(p, k, "header_align").as_str() {
        "Start" => CrossAxisAlignment::Start,
        "End" => CrossAxisAlignment::End,
        _ => CrossAxisAlignment::Center,
    };
    let row = compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: cross, ..FlexSpec::default() }, &row);
    let row = compose::proxy(&mut cx.tree, Paint::None, Some(row), "InkWell");
    // The header a tap toggles in the preview (Tap Header to Toggle).
    cx.part(n.id, row);
    // The body: both children are in the tree, the hidden one positioned and invisible.
    let collapsed = compose::container(&mut cx.tree, compose::ContainerSpec::default());
    let kids = cx.children(n);
    let column = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
    let expanded = compose::flex(&mut cx.tree, column, &kids);
    let (shown, hidden) = if open { (expanded, collapsed) } else { (collapsed, expanded) };
    let shown = compose::align(&mut cx.tree, Alignment::TOP_LEFT, Some(shown));
    let hidden = compose::align(&mut cx.tree, Alignment::TOP_LEFT, Some(hidden));
    let hidden = compose::proxy(&mut cx.tree, Paint::Opacity(0.0), Some(hidden), "FadeTransition");
    let hidden = compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), top: Some(0.0), right: Some(0.0), ..Positioned::default() }, hidden);
    let body = compose::stack(&mut cx.tree, StackSpec { clip: false, ..StackSpec::default() }, &[hidden, shown]);
    let body = compose::proxy(&mut cx.tree, Paint::None, Some(body), "AnimatedSize");
    let body = compose::proxy(&mut cx.tree, Paint::Clip { radius: None, oval: false }, Some(body), "ClipRect");
    let panel = FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() };
    let panel = compose::flex(&mut cx.tree, panel, &[row, body]);
    let (width, height) = reserved::dims(cx, p);
    let color = crate::widget_specs::color(p, k, "background");
    let color = (color != crate::model::ColorRef::None).then(|| cx.color(&color));
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, color, child: Some(panel), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Expandable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["title"]["default"], &props["title"]["bindable"]), (&json!("Expandable header"), &json!("text")));
        assert_eq!(props["activeView"]["choices"], json!(["collapsed", "expanded"]));
        assert_eq!(props["expandedAlignment"]["choices"], json!(["center", "start", "end"]));
        // The rows' defaults hold while their entries aren't stored.
        for name in ["activeView", "initiallyExpanded", "backgroundColor", "showTrailingIcon", "expandIcon", "iconSize", "iconColor"] {
            assert_eq!(props[name]["default"], Value::Null, "{name}");
        }
        assert_eq!((&props["initiallyExpanded"]["bindable"], &props["showTrailingIcon"]["bindable"]), (&json!("initial"), &json!("has_icon")));
        assert!(schema["description"].as_str().unwrap().contains("ExpandablePanel"));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the Expandable and its ExpandablePanel (each setting written); wrong values are refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Header Demo");
        let mut expandable = Node::new(Kind::Expandable);
        expandable.children.push(Node::new(Kind::Text));
        let id = expandable.id;
        p.pages[0].root.children.push(expandable);
        set(&mut p, id, json!({ "title": "More", "activeView": "expanded", "initiallyExpanded": true, "tapHeaderToExpand": false, "tapBodyToExpand": true, "tapBodyToCollapse": true,
            "backgroundColor": "Primary", "expandedAlignment": "start", "showTrailingIcon": false, "expandIcon": "add", "collapseIcon": "remove", "iconSize": 20, "iconColor": "#E53935" })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!(n.props.text(), "More");
        assert_eq!((n.props.spec["view"].as_str(), n.props.spec["header_align"].as_str(), n.props.spec["icon_color"].as_str()), ("Expanded", "Start", "#e53935ff"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let controller = format!("controller: _ffExpandableControllers['{id}'] ??= ExpandableController(initialExpanded: true),");
        for line in ["color: AppTheme.of(context).primary,\n", "child: ExpandableNotifier(", &controller, "child: ExpandablePanel(",
            "header: Text('More', style: AppTheme.of(context).titleMedium),", "collapsed: Container(),", "expanded: Column(", "mainAxisSize: MainAxisSize.min,",
            "children: <Widget>[", "Text('Hello World',", "theme: ExpandableThemeData(", "tapHeaderToExpand: false,", "tapBodyToExpand: true,", "tapBodyToCollapse: true,",
            "headerAlignment: ExpandablePanelHeaderAlignment.top,", "hasIcon: false,", "expandIcon: Icons.add,", "collapseIcon: Icons.remove,", "iconSize: 20.0,", "iconColor: Color(0xFFE53935),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(code.contains("final Map<String, ExpandableController> _ffExpandableControllers = {};") && crate::codegen::pubspec(&p).text.contains("expandable: 5.0.1"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["expandedAlignment"], &view["props"]["iconColor"], &view["props"]["iconSize"]),
            (&json!("More"), &json!("start"), &json!("#E53935"), &json!(20)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("text"), "{view}");
        // Null gives a row back its default.
        set(&mut p, id, json!({ "expandedAlignment": null, "backgroundColor": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("headerAlignment: ExpandablePanelHeaderAlignment.center,") && !code.contains("color: AppTheme.of(context).primary,\n"), "{code}");
        for (prop, wrong, message) in [("expandedAlignment", json!("left"), "\"expandedAlignment\" is one of center, start, end"), ("activeView", json!("open"), "\"activeView\" is one of collapsed, expanded"),
            ("initiallyExpanded", json!(1), "\"initiallyExpanded\" can't be 1"), ("title", json!(3), "\"title\" can't be 3")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    /// The panel's ⚙ (Tap Body to Expand, Initially Expanded, Has Icon, the icons, Icon Size), a fixed width and the
    /// Additional Flutter Properties are exported; Toggle Expandable toggles the Expandable's controller.
    #[test]
    fn variables_size_additional_properties_and_toggle_are_exported() {
        use crate::model::{SizeMode, VarType, Variable};
        let mut p = Project::blank("Expandable");
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("value", VarType::Double, "18"));
        let mut expandable = Node::new(Kind::Expandable);
        for (key, name, ty) in [("tap_expand", "flag", "Boolean"), ("initial", "flag", "Boolean"), ("has_icon", "flag", "Boolean"), ("icon_size", "value", "Double"), ("collapsed_icon", "glyph", "Json")] {
            expandable.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        expandable.props.width_mode = SizeMode::Fixed;
        expandable.props.width = 240.0;
        expandable.inspector.additional_properties = "controller: null,".into();
        let id = expandable.id;
        let mut call = crate::actions::new_call(crate::actions::def("toggle_expandable").unwrap());
        call.params.insert("widget".into(), id.to_string());
        let button = Node::new(Kind::Button).on_tap(crate::model::Action::Do(call));
        p.pages[0].root.children = vec![expandable, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["width: 240.0,", "ExpandableController(initialExpanded: AppState().flag),", "tapBodyToExpand: AppState().flag,", "hasIcon: AppState().flag,",
            "expandIcon: AppState().glyph,", "collapseIcon: Icons.expand_less,", "iconSize: (AppState().value).toDouble(),", "controller: null,",
            &format!("_ffExpandableControllers['{id}']?.toggle();")] {
            assert!(code.contains(line), "{line}\n{code}");
        }
    }
}
