use crate::export::codegen::{Gen, icon};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use serde_json::json;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Expandable,
    label: "Expandable",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Expandable Properties"),
    packages: &["expandable"],
    stored: &["spec.header_style", "spec.header_size", "spec.header_bold", "spec.header_color"],
    description: "A header that shows or hides its body when tapped (the expandable package's ExpandablePanel, as the original): the header's text and its children as the expanded body. The Toggle Expandable action opens or closes it.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("widget-tree-icons", '\u{e800}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Tap Body to Expand", "Initially Expanded", "Has Icon"],
    plain_half: &[],
    plain_icon_titles: true,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Expandable header".into();
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    p.flex = 1;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    let slot = |name: &str, child: Node| { let mut s = Node::new(Kind::PlaceholderWidget).kids(vec![child]); s.name = name.into(); s };
    let body = |t: &str| Node::new(Kind::Column).kids(vec![super::sample_text(t, "Label Medium")]);
    vec![
        slot(super::expandable::HEADER, super::sample_text("Header", "Title Large")),
        slot(super::expandable::COLLAPSED, body("Collapsed body text")),
        slot(super::expandable::EXPANDED, body("Expanded body text")),
    ]
}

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
    r("Collapsed Icon", "collapsed_icon", F::Icon("")).when("has_icon"),
    r("Expanded Icon", "expanded_icon", F::Icon("")).when("has_icon"),
    h("Icon Size", "icon_size", F::Opt).when("has_icon"), h("Icon Color", "icon_color", F::Color("")).when("has_icon"),
    r("Icon Padding", "icon_padding", F::Pad(0.0, 0.0, 0.0, 0.0)).when("has_icon"),
];

pub(crate) const VIEWS: &[(&str, &str)] = &[("Collapsed", "collapsed"), ("Expanded", "expanded")];

pub(crate) const ALIGNS: &[(&str, &str)] = &[("Center", "center"), ("Start", "start"), ("End", "end")];

static PROPS: [PropSpec; 13] = [
    PropSpec { name: "title", label: "Header", ty: PropType::Text, optional: false, help: "the header's text (ExpandablePanel's header: Text(…) in Title Medium)", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("title", v)?; Ok(()) }, ff: None, dart: None },
    spec_prop!("activeView", "Active View", PropType::Choice(&["collapsed", "expanded"]), SpecValue::Choice(VIEWS), "view", None,
        "the view the editor's canvas shows; null: collapsed; not exported"),
    spec_prop!("initiallyExpanded", "Initially Expanded", PropType::Bool, SpecValue::Bool, "initial", Some("initial"),
        "open when the page shows (the controller's initialExpanded); null: false"),
    spec_prop!("tapHeaderToExpand", "Tap Header to Toggle", PropType::Bool, SpecValue::Bool, "tap_header", None, "null: true").with_ff("expandable.tapHeaderToToggleValue"),
    spec_prop!("tapBodyToExpand", "Tap Body to Expand", PropType::Bool, SpecValue::Bool, "tap_expand", Some("tap_expand"), "null: false").with_ff("expandable.tapBodyToExpandValue"),
    spec_prop!("tapBodyToCollapse", "Tap Body to Collapse", PropType::Bool, SpecValue::Bool, "tap_collapse", None, "null: false").with_ff("expandable.tapBodyToCollapseValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"),
        "the background, open or closed (the Container's color); null or \"\": none").with_ff("expandable.backgroundColorValue"),
    spec_prop!("expandedAlignment", "Header Alignment", PropType::Choice(&["center", "start", "end"]), SpecValue::Choice(ALIGNS), "header_align", None,
        "the header beside its icon: ExpandablePanelHeaderAlignment.center, top or bottom; null: center"),
    spec_prop!("showTrailingIcon", "Has Icon", PropType::Bool, SpecValue::Bool, "has_icon", Some("has_icon"),
        "the arrow at the end of the header; null: true").with_ff("expandable.hasIcon"),
    spec_prop!("expandIcon", "Collapsed Icon", PropType::Text, SpecValue::Text, "collapsed_icon", Some("collapsed_icon"),
        "the icon while collapsed, a Material icon's name; null: expand_more; a String variable on it keeps this icon"),
    spec_prop!("collapseIcon", "Expanded Icon", PropType::Text, SpecValue::Text, "expanded_icon", Some("expanded_icon"),
        "the icon while expanded, a Material icon's name; null: expand_less; a String variable on it keeps this icon"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: the package's").with_ff("expandable.iconSizeValue"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"),
        "the arrow's colour, open or closed; null or \"\": the theme's").with_ff("expandable.iconColorValue"),
];

pub const HEADER: &str = "Header";

pub const COLLAPSED: &str = "Collapsed View";

pub const EXPANDED: &str = "Expanded View";

pub fn slots(n: &Node) -> Option<[&Node; 3]> {
    match n.children.as_slice() {
        [h, c, e] if [h, c, e].iter().all(|s| s.kind == Kind::PlaceholderWidget) => Some([h, c, e]),
        _ => None,
    }
}

pub fn controller(id: impl std::fmt::Display) -> String {
    format!("_expandableControllers['{id}']")
}

pub(crate) fn header(p: &WidgetProps) -> (WidgetProps, [f32; 4]) {
    let spec = |k: &str| p.spec.get(k).map(|v| v.trim()).filter(|v| !v.is_empty());
    let mut h = WidgetProps::default();
    *h.style_mut() = spec("header_style").unwrap_or("Title Medium").into();
    *h.text_mut() = p.text().clone();
    if let Some(size) = spec("header_size").and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0) { *h.font_size_mut() = size; }
    if spec("header_bold") == Some("true") { *h.bold_mut() = true; }
    if let Some(c) = spec("header_color") { *h.color_mut() = crate::editor::property::widget_specs::decode_color(c); }
    if p.spec.contains_key("weight_regular") { h.spec.insert("weight_regular".into(), "1".into()); }
    let pad: Vec<f32> = spec("header_padding").map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    (h, if pad.len() == 4 { [pad[0], pad[1], pad[2], pad[3]] } else { [0.0; 4] })
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let icon_of = |g: &Gen, key: &str| {
        let name = ws::text(p, k, key);
        let bound = p.bindings.contains_key(key);
        if name.is_empty() && !bound { return None; }
        let name = if name.is_empty() { if key == "collapsed_icon" { "expand_more".to_string() } else { "expand_less".to_string() } } else { name };
        Some(if bound { g.bound_icon(p, key, &name) } else { icon(&name) })
    };
    let (expand_icon, collapse_icon) = (icon_of(g, "collapsed_icon"), icon_of(g, "expanded_icon"));
    let alignment = match ws::text(p, k, "header_align").as_str() { "Start" => "top", "End" => "bottom", _ => "center" };
    let theme = Call::new("ExpandableThemeData")
        .arg("tapHeaderToExpand", g.spec_on(p, k, "tap_header"))
        .arg("tapBodyToExpand", g.spec_on(p, k, "tap_expand"))
        .arg("tapBodyToCollapse", g.spec_on(p, k, "tap_collapse"))
        .arg("headerAlignment", format!("ExpandablePanelHeaderAlignment.{alignment}"))
        .arg("hasIcon", g.spec_on(p, k, "has_icon"))
        .arg_if(expand_icon.is_some(), "expandIcon", || expand_icon.clone().unwrap_or_default())
        .arg_if(collapse_icon.is_some(), "collapseIcon", || collapse_icon.clone().unwrap_or_default())
        .arg_if(ws::opt(p, k, "icon_size").is_some() || p.bindings.contains_key("icon_size"), "iconSize", || format!("{:.1}", g.number(p, "icon_size", ws::opt(p, k, "icon_size").unwrap_or(0.0))))
        .arg_if(g.spec_color(p, k, "icon_color").is_some(), "iconColor", || g.spec_color(p, k, "icon_color").unwrap_or_default())
        .arg_if(ws::pad(p, k, "icon_padding") != [0.0; 4], "iconPadding", || {
            let e = ws::pad(p, k, "icon_padding");
            if e.iter().all(|v| *v == e[0]) { format!("EdgeInsets.all({:.1})", e[0]) } else { format!("EdgeInsets.fromLTRB({:.1}, {:.1}, {:.1}, {:.1})", e[0], e[1], e[2], e[3]) }
        });
    let (w, h, color) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height), g.spec_color(p, k, "background"));
    let boxed = w.is_some() || h.is_some() || color.is_some();
    let at = ind + if boxed { 3 } else { 2 };
    let panel = if let Some([header, collapsed, expanded]) = slots(n) {
        let views = g.block(at, |g, at| {
            for (name, slot) in [("header", header), ("collapsed", collapsed), ("expanded", expanded)] {
                g.line(at, &format!("{name}:"));
                g.node(slot, at + 1);
            }
        });
        Call::new("ExpandablePanel").arg_block(views)
    } else {
    let expanded = Call::new("Column").arg("mainAxisSize", "MainAxisSize.min").children(g.children_block(n, at + 1, None));
    Call::new("ExpandablePanel")
        .arg("header", {
            let (props, pad) = header(p);
            let mut text_node = n.clone();
            text_node.kind = Kind::Text;
            text_node.props = props;
            let text = format!("Text({}, style: {})", g.bound_text(p, "text", p.text()), crate::widget::text::text_style(g, &text_node));
            if pad == [0.0; 4] { text } else { format!("Padding(padding: {}, child: {text})", crate::export::codegen::edge(&pad)) }
        })
        .arg("collapsed", "Container()")
        .arg_call("expanded", expanded)
    };
    let panel = panel.arg_call("theme", theme);
    let notifier = Call::new("ExpandableNotifier")
        .arg("controller", format!("{} ??= ExpandableController(initialExpanded: {})", controller(n.id), g.spec_on(p, k, "initial")))
        .arg_call("child", panel);
    if !boxed { return notifier; }
    let mut c = Call::new("Container");
    if let Some(w) = w { c = c.arg("width", w); }
    if let Some(h) = h { c = c.arg("height", h); }
    if let Some(color) = color { c = c.arg("color", color); }
    c.arg_call("child", notifier)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Expandable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["title"]["default"], &props["title"]["bindable"]), (&json!("Expandable header"), &json!("text")));
        assert_eq!(props["activeView"]["choices"], json!(["collapsed", "expanded"]));
        assert_eq!(props["expandedAlignment"]["choices"], json!(["center", "start", "end"]));
        for name in ["activeView", "initiallyExpanded", "backgroundColor", "showTrailingIcon", "expandIcon", "iconSize", "iconColor"] {
            assert_eq!(props[name]["default"], Value::Null, "{name}");
        }
        assert_eq!((&props["initiallyExpanded"]["bindable"], &props["showTrailingIcon"]["bindable"]), (&json!("initial"), &json!("has_icon")));
        assert!(schema["description"].as_str().unwrap().contains("ExpandablePanel"));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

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
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let controller = format!("controller: _expandableControllers['{id}'] ??= ExpandableController(initialExpanded: true),");
        for line in ["color: context.appColors.primary,\n", "child: ExpandableNotifier(", &controller, "child: ExpandablePanel(",
            "header: Text('More', style: context.appTextStyles.titleMedium),", "collapsed: Container(),", "expanded: Column(", "mainAxisSize: MainAxisSize.min,",
            "children: <Widget>[", "Text('Hello World',", "theme: ExpandableThemeData(", "tapHeaderToExpand: false,", "tapBodyToExpand: true,", "tapBodyToCollapse: true,",
            "headerAlignment: ExpandablePanelHeaderAlignment.top,", "hasIcon: false,", "expandIcon: Icons.add,", "collapseIcon: Icons.remove,", "iconSize: 20.0,", "iconColor: Color(0xFFE53935),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(code.contains("final Map<String, ExpandableController> _expandableControllers = {};") && crate::export::codegen::pubspec(&p).text.contains("expandable: 5.0.1"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["expandedAlignment"], &view["props"]["iconColor"], &view["props"]["iconSize"]),
            (&json!("More"), &json!("start"), &json!("#E53935"), &json!(20)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("text"), "{view}");
        set(&mut p, id, json!({ "expandedAlignment": null, "backgroundColor": null })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("headerAlignment: ExpandablePanelHeaderAlignment.center,") && !code.contains("color: context.appColors.primary,\n"), "{code}");
        for (prop, wrong, message) in [("expandedAlignment", json!("left"), "\"expandedAlignment\" is one of center, start, end"), ("activeView", json!("open"), "\"activeView\" is one of collapsed, expanded"),
            ("initiallyExpanded", json!(1), "\"initiallyExpanded\" can't be 1"), ("title", json!(3), "\"title\" can't be 3")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    #[test]
    fn variables_size_additional_properties_and_toggle_are_exported() {
        use crate::core::model::{SizeMode, VarType, Variable};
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
        let mut call = crate::action::new_call(crate::action::def("toggle_expandable").unwrap());
        call.params.insert("widget".into(), id.to_string());
        let button = Node::new(Kind::Button).on_tap(crate::core::model::Action::Do(call));
        p.pages[0].root.children = vec![expandable, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["width: 240.0,", "ExpandableController(initialExpanded: flag),", "tapBodyToExpand: flag,", "hasIcon: flag,",
            "expandIcon: glyph,", "iconSize: (value).toDouble(),", "controller: null,",
            &format!("_expandableControllers['{id}']?.toggle();")] {
            assert!(code.contains(line), "{line}\n{code}");
        }
    }
}
