use crate::export::codegen::{Gen, edge};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Trigger};
use serde_json::{Value, json};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, color_from, color_value, from, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PageView,
    label: "PageView",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["smooth_page_indicator"],
    stored: &[],
    description: "Pages swiped one at a time (Flutter PageView with a PageController kept in the page state), in a Container of its width and height, with smooth_page_indicator dots over them (showIndicator). Its children are its pages: each a PlaceholderWidget (\"PageView Page\") whose one child is the page's content (a Column on a new PageView, which has three). Keep at least one page. Its On Page Swipe actions run when the page changes (onPageChanged); the Control Page View action moves it.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e917}'),
    value: None,
    triggers: &[crate::core::model::Trigger::OnPageSwipe],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::page_view::unwritten,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 500.0;
    p.flex = 1;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    (0..3).map(|_| super::tab_bar::default_tab_page()).collect()
}

pub const PAGE_INDICATOR_IMPORT: &str = "import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;";

pub fn uses_page_indicator(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::PageView && n.props.page_view().show_indicator)
}

macro_rules! view_value {
    ($name:literal, $label:literal, $ty:expr, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[concat!("page_view.", stringify!($field))],
            get: |p| json!(p.page_view().$field), set: |p, v| { p.page_view_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! view_color {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: $binding, fields: &[concat!("page_view.", stringify!($field))],
            get: |p| color_value(&p.page_view().$field), set: |p, v| { p.page_view_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

pub(super) fn axis_value(vertical: bool) -> Value {
    json!(if vertical { "vertical" } else { "horizontal" })
}

pub(super) fn axis_from(name: &str, v: Value) -> Result<bool, String> {
    let s: String = from(name, v)?;
    match s.as_str() {
        "horizontal" => Ok(false),
        "vertical" => Ok(true),
        _ => Err(format!("\"{name}\" is one of horizontal, vertical")),
    }
}

pub(super) const ACTIVE_PAGE: PropSpec = spec_prop!("activePage", "Active Page", PropType::Integer, SpecValue::Number, "active_page", None,
    "the page the editor's canvas shows, 0 for the first; null: the first; not exported");

static PROPS: [PropSpec; 18] = [
    PropSpec { name: "scrollDirection", label: "Axis", ty: PropType::Choice(&["horizontal", "vertical"]), optional: false, help: "the pages' axis (and the dots')", binding: None,
        fields: &["page_view.vertical"], get: |p| axis_value(p.page_view().vertical), set: |p, v| { p.page_view_mut().vertical = axis_from("scrollDirection", v)?; Ok(()) }, ff: None, dart: None },
    view_value!("allowSwipe", "Allow swipe scrolling", PropType::Bool, allow_swipe, None, "false: the pages don't swipe (physics: const NeverScrollableScrollPhysics())").with_ff("pageView.allowScrolling"),
    view_value!("keepAlive", "Keep Page State Alive", PropType::Bool, keep_alive, None, "each page keeps its state off-screen (KeepAliveWidgetWrapper)").with_ff("pageView.keepPagesAlive"),
    view_value!("updateOnSwipe", "Update Page on Swipe", PropType::Bool, update_on_swipe, None, "the page rebuilds when the page changes (onPageChanged: (_) => safeSetState(() {})); On Page Swipe actions do it anyway").with_ff("pageView.updatePageOnSwipe"),
    view_value!("margin", "Margin", PropType::Object, margin, None, "[start, top, end, bottom] around the pages (a Padding inside the Stack, the dots outside it); written when not all 0"),
    view_value!("initialPage", "Initial Page Index", PropType::Integer, initial_index, Some("initial_page_index"), "the PageController's initialPage, at most the last page (its variable too)").with_ff("pageView.initialPageIndexValue"),
    view_value!("showIndicator", "Show Indicator", PropType::Bool, show_indicator, None, "the SmoothPageIndicator dots over the pages").with_ff("pageView.indicatorOptions.hasIndicator"),
    PropSpec { name: "indicatorAlignment", label: "Indicator Alignment", ty: PropType::Choice(super::stack::ALIGNMENTS), optional: false,
        help: "where the dots sit (an AlignmentDirectional); {\"x\": …, \"y\": …} for another point", binding: None, fields: &["page_view.indicator_x", "page_view.indicator_y"],
        get: |p| {
            let (x, y) = (p.page_view().indicator_x, p.page_view().indicator_y);
            let grid = |v: f32| [-1.0, 0.0, 1.0].contains(&v);
            if grid(x) && grid(y) { json!(super::stack::ALIGNMENTS[((y + 1.0) * 3.0 + x + 1.0) as usize]) } else { json!({ "x": x, "y": y }) }
        },
        set: |p, v| {
            let (x, y) = match v.as_str() {
                Some(name) => {
                    let i = super::stack::ALIGNMENTS.iter().position(|a| *a == name).ok_or_else(|| format!("\"indicatorAlignment\" is one of {}", super::stack::ALIGNMENTS.join(", ")))?;
                    ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0)
                }
                None => {
                    #[derive(serde::Deserialize)]
                    struct Point { x: f32, y: f32 }
                    let point: Point = from("indicatorAlignment", v)?;
                    (point.x, point.y)
                }
            };
            p.page_view_mut().indicator_x = x;
            p.page_view_mut().indicator_y = y;
            Ok(())
        }, ff: None, dart: None },
    view_value!("indicatorPadding", "Padding", PropType::Object, indicator_padding, None, "[start, top, end, bottom] around the dots"),
    view_color!("dotColor", "Inactive Color", inactive_color, Some("indicator_inactive"), "the other pages' dots").with_ff("pageView.indicatorOptions.inactiveColorValue"),
    view_color!("activeDotColor", "Active Color", active_color, Some("indicator_active"), "the current page's dot").with_ff("pageView.indicatorOptions.activeColorValue"),
    view_value!("dotWidth", "Dot Width", PropType::Number, dot_width, Some("dot_width"), "").with_ff("pageView.indicatorOptions.dotWidthValue"),
    view_value!("dotHeight", "Dot Height", PropType::Number, dot_height, Some("dot_height"), "").with_ff("pageView.indicatorOptions.dotHeightValue"),
    view_value!("dotSpacing", "Spacing", PropType::Number, spacing, Some("dot_spacing"), "the space between the dots (the effect's spacing)").with_ff("pageView.indicatorOptions.spacingValue"),
    view_value!("expansionFactor", "Expansion Factor", PropType::Number, expansion_factor, Some("expansion_factor"), "above 1: ExpandingDotsEffect, the current dot that much wider; else SlideEffect (from a variable: chosen when the app runs)").with_ff("pageView.indicatorOptions.expansionFactor"),
    view_value!("dotRadius", "Border Radius", PropType::Number, radius, Some("dot_radius"), "the dots' corner radius (the effect's radius)").with_ff("pageView.indicatorOptions.borderRadiusValue"),
    PropSpec { name: "paintStyle", label: "Outline", ty: PropType::Choice(&["fill", "stroke"]), optional: false, help: "stroke: the dots drawn as outlines (the Outline switch)", binding: None,
        fields: &["page_view.outline"], get: |p| json!(if p.page_view().outline { "stroke" } else { "fill" }),
        set: |p, v| {
            let s: String = from("paintStyle", v)?;
            p.page_view_mut().outline = match s.as_str() { "fill" => false, "stroke" => true, _ => return Err("\"paintStyle\" is one of fill, stroke".into()) };
            Ok(())
        }, ff: None, dart: None },
    ACTIVE_PAGE,
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let v = p.page_view();
    let count = n.children.len().max(1);
    let controller = format!("_pageControllers['{}']", n.id);
    let generated = g.dynamic_items(n).map(|(list, _)| list);
    let initial = match (crate::core::bindings::dart_value(g.project, p, "initial_page_index"), &generated) {
        (Some(i), None) => format!("({i}).toInt().clamp(0, {})", count - 1),
        (Some(i), Some(_)) => format!("({i}).toInt()"),
        (None, None) => (v.initial_index as usize).min(count - 1).to_string(),
        (None, Some(_)) => v.initial_index.to_string(),
    };
    let axis = if v.vertical { "Axis.vertical" } else { "Axis.horizontal" };
    let margin = v.margin != [0.0; 4];
    let pv = ind + if margin { 4 } else { 3 };
    let on_swipe = n.flows.iter().any(|f| f.trigger == Trigger::OnPageSwipe);
    let mut view = Call::new("PageView");
    if on_swipe {
        let body = g.callback_body(n, &[Trigger::OnPageSwipe], "value");
        view = view.inline(format!("onPageChanged: (value) async {{\n{body}}}"));
    }
    let pages = g.block(pv + 1, |g, at| {
        if generated.is_some() {
            g.line(at, "children:");
            g.dynamic_list(n, at + 1, "", None);
            return;
        }
        g.line(at, "children: [");
        for page in &n.children {
            if v.keep_alive {
                g.line(at + 1, "KeepAliveWidgetWrapper(");
                g.line(at + 2, "builder: (context) =>");
                g.node(page, at + 3);
                g.line(at + 1, "),");
            } else {
                g.node(page, at + 1);
            }
        }
        g.line(at, "],");
    });
    let view = view
        .arg("controller", format!("{controller} ??= PageController(initialPage: {initial})"))
        .arg_if(v.update_on_swipe && !on_swipe, "onPageChanged", || "(_) => safeSetState(() {})".into())
        .arg("scrollDirection", axis)
        .arg_if(!v.allow_swipe, "physics", || "const NeverScrollableScrollPhysics()".into())
        .arg_block(pages);
    let mut children = vec![if margin { Call::new("Padding").inline(format!("padding: {}", edge(&v.margin))).child_inline(view) } else { view }];
    if v.show_indicator {
        let effect = |expanding: bool| Call::new(if expanding { "smooth_page_indicator.ExpandingDotsEffect" } else { "smooth_page_indicator.SlideEffect" })
            .arg_if(expanding, "expansionFactor", || format!("{:.1}", g.number(p, "expansion_factor", v.expansion_factor)))
            .arg("spacing", format!("{:.1}", g.number(p, "dot_spacing", v.spacing)))
            .arg("radius", format!("{:.1}", g.number(p, "dot_radius", v.radius)))
            .arg("dotWidth", format!("{:.1}", g.number(p, "dot_width", v.dot_width)))
            .arg("dotHeight", format!("{:.1}", g.number(p, "dot_height", v.dot_height)))
            .arg("dotColor", g.bound_color(p, "indicator_inactive", &v.inactive_color))
            .arg("activeDotColor", g.bound_color(p, "indicator_active", &v.active_color))
            .arg("paintStyle", if v.outline { "PaintingStyle.stroke" } else { "PaintingStyle.fill" });
        let bound_factor = crate::core::bindings::dart_value(g.project, p, "expansion_factor");
        let effect_code = bound_factor.as_ref().map(|f| format!("({f}) > 1 ? {} : {}", effect(true).flat(), effect(false).flat()));
        let effect = effect(v.expansion_factor > 1.0);
        let on_dot = vec![
            (Some(0), "onDotClicked: (i) async {".to_string()),
            (Some(1), format!("await {controller}!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);")),
            (Some(1), "safeSetState(() {});".to_string()),
            (Some(0), "},".to_string()),
        ];
        let dots = Call::new("smooth_page_indicator.SmoothPageIndicator")
            .arg("controller", format!("{controller} ??= PageController(initialPage: {initial})"))
            .arg("count", generated.as_ref().map(|list| format!("({list}).length")).unwrap_or_else(|| n.children.len().to_string()))
            .arg("axisDirection", axis)
            .arg_block(on_dot);
        let dots = match effect_code { Some(code) => dots.arg("effect", code), None => dots.arg_call("effect", effect) };
        let padded = Call::new("Padding").inline(format!("padding: {}", edge(&v.indicator_padding))).child_inline(dots);
        children.push(Call::new("Align").inline(format!("alignment: AlignmentDirectional({:.1}, {:.1})", v.indicator_x, v.indicator_y)).child_open(padded));
    }
    let mut c = Call::new("Container");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { c = c.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", h); }
    c.arg_call("child", Call::new("Stack").arg_list("children", children))
}

pub fn unwritten(n: &crate::core::model::Node, setting: &str) -> Option<&'static str> {
    (!n.props.page_view().show_indicator && setting.starts_with("pageView.indicatorOptions.") && setting != "pageView.indicatorOptions.hasIndicator")
        .then_some("the page view has no indicator (hasIndicator off): its dots' settings aren't written")
}

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::PageView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["scrollDirection"]["default"], json!("horizontal"));
        assert_eq!(props["scrollDirection"]["choices"], json!(["horizontal", "vertical"]));
        assert_eq!((&props["allowSwipe"]["default"], &props["keepAlive"]["default"], &props["updateOnSwipe"]["default"]), (&json!(true), &json!(false), &json!(false)));
        assert_eq!(props["margin"]["default"], json!([0.0, 0.0, 0.0, 40.0]));
        assert_eq!(props["initialPage"]["bindable"], json!("initial_page_index"));
        assert_eq!(props["indicatorAlignment"]["default"], json!("bottomCenter"));
        assert_eq!(props["indicatorPadding"]["default"], json!([0.0, 0.0, 0.0, 16.0]));
        assert_eq!((&props["dotColor"]["default"], &props["activeDotColor"]["default"]), (&json!("Accent 1"), &json!("Primary")));
        assert_eq!((&props["dotSpacing"]["bindable"], &props["dotRadius"]["bindable"]), (&json!("dot_spacing"), &json!("dot_radius")));
        assert_eq!(props["expansionFactor"]["default"], json!(1.0));
        assert_eq!(props["paintStyle"]["default"], json!("fill"));
        assert_eq!(props["activePage"]["default"], Value::Null);
        let description = schema["description"].as_str().unwrap();
        for word in ["PlaceholderWidget", "PageView Page", "On Page Swipe", "smooth_page_indicator"] {
            assert!(description.contains(word), "{word}");
        }
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Pages");
        let view = Node::new(Kind::PageView);
        let id = view.id;
        p.pages[0].root.children.push(view);
        set(&mut p, id, json!({ "scrollDirection": "vertical", "allowSwipe": false, "keepAlive": true, "updateOnSwipe": true, "margin": [4, 8, 12, 16], "initialPage": 2,
            "indicatorAlignment": "topStart", "indicatorPadding": [1, 2, 3, 4], "dotColor": "#123456", "activeDotColor": "Secondary", "dotWidth": 12, "dotHeight": 6,
            "dotSpacing": 4.5, "expansionFactor": 3, "dotRadius": 2, "paintStyle": "stroke", "activePage": 1 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        let v = n.props.page_view();
        assert!(v.vertical && !v.allow_swipe && v.keep_alive && v.update_on_swipe && v.outline);
        assert_eq!((v.indicator_x, v.indicator_y, v.inactive_color.clone()), (-1.0, -1.0, ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        assert_eq!(n.props.spec.get("active_page").map(String::as_str), Some("1"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 12.0, 16.0), child:", &format!("controller: _pageControllers['{id}'] ??= PageController(initialPage: 2),"),
            "onPageChanged: (_) => safeSetState(() {}),", "scrollDirection: Axis.vertical,", "physics: const NeverScrollableScrollPhysics(),", "KeepAliveWidgetWrapper(",
            "Align(alignment: AlignmentDirectional(-1.0, -1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), child:", "axisDirection: Axis.vertical,",
            "effect: smooth_page_indicator.ExpandingDotsEffect(", "expansionFactor: 3.0,", "spacing: 4.5,", "radius: 2.0,", "dotWidth: 12.0,", "dotHeight: 6.0,",
            "dotColor: Color(0xFF123456),", "activeDotColor: context.appColors.secondary,", "paintStyle: PaintingStyle.stroke,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["scrollDirection"], &view["props"]["indicatorAlignment"], &view["props"]["activePage"]), (&json!("vertical"), &json!("topStart"), &json!(1)));
        assert!(!view["props"].as_object().unwrap().contains_key("page_view") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, id, json!({ "indicatorAlignment": { "x": 0.5, "y": 1 }, "showIndicator": false, "margin": [0, 0, 0, 0], "activePage": null })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.page_view().indicator_x, n.props.spec.get("active_page")), (0.5, None));
        let view = crate::ai::builder::compact_node(n);
        assert_eq!(view["props"]["indicatorAlignment"], json!({ "x": 0.5, "y": 1.0 }));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("SmoothPageIndicator") && !code.contains("smooth_page_indicator.dart") && !code.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 0.0)"), "{code}");
        for (prop, wrong, message) in [("scrollDirection", json!("up"), "\"scrollDirection\" is one of horizontal, vertical"), ("paintStyle", json!("dashed"), "\"paintStyle\" is one of fill, stroke"),
            ("indicatorAlignment", json!("middle"), "\"indicatorAlignment\" is one of topStart"), ("initialPage", json!(-1), "\"initialPage\" can't be -1"), ("margin", json!(4), "\"margin\" can't be 4")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    #[test]
    fn the_panel_variables_are_exported() {
        let mut p = Project::blank("Pages");
        for (name, ty, value) in [("count", crate::core::model::VarType::Integer, "1"), ("value", crate::core::model::VarType::Double, "4"), ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut view = Node::new(Kind::PageView);
        for (key, name, ty) in [("initial_page_index", "count", "Integer"), ("indicator_inactive", "tint", "Color"), ("indicator_active", "tint", "Color"), ("dot_width", "value", "Double"),
            ("dot_height", "count", "Integer"), ("dot_spacing", "value", "Double"), ("expansion_factor", "value", "Double"), ("dot_radius", "value", "Double")] {
            bind(&mut view, key, name, ty);
        }
        let id = view.id;
        p.pages[0].root.children.push(view);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let effect = "smooth_page_indicator.ExpandingDotsEffect(expansionFactor: (value).toDouble(), spacing: (value).toDouble(), radius: (value).toDouble(), dotWidth: (value).toDouble(), dotHeight: (appCount).toDouble(), dotColor: tint, activeDotColor: tint, paintStyle: PaintingStyle.fill)";
        for line in [format!("controller: _pageControllers['{id}'] ??= PageController(initialPage: (appCount).toInt().clamp(0, 2)),"),
            format!("effect: (value) > 1 ? {effect} : smooth_page_indicator.SlideEffect(")] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
    }

    #[test]
    fn control_page_view_and_carousel_move_their_controllers() {
        let mut p = Project::blank("Pages");
        let view = Node::new(Kind::PageView);
        let carousel = Node::new(Kind::Carousel);
        let (view_id, carousel_id) = (view.id, carousel.id);
        let control = |kind: &str, widget: u64, action: &str| {
            let mut call = crate::action::new_call(crate::action::def(kind).unwrap());
            call.params.insert("widget".into(), widget.to_string());
            call.params.insert("action".into(), action.into());
            call.params.insert("index".into(), "2".into());
            crate::core::model::Action::Do(call)
        };
        let mut button = Node::new(Kind::Button).on_tap(control("page_view", view_id, "Next"));
        button.flows[0].actions.push(control("page_view", view_id, "Jump To"));
        button.flows[0].actions.push(control("carousel", carousel_id, "Previous"));
        p.pages[0].root.children = vec![view, carousel, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in [format!("await _pageControllers['{view_id}']?.nextPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
            format!("await _pageControllers['{view_id}']?.animateToPage(2, duration: Duration(milliseconds: 500), curve: Curves.ease);"),
            format!("await _carouselControllers['{carousel_id}']?.previousPage(duration: Duration(milliseconds: 300), curve: Curves.ease);")] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
        assert!(!code.contains("needs its online service"), "{code}");
    }

    #[test]
    fn generated_pages_are_one_a_list_item() {
        let mut p = Project::blank("Pages");
        let mut items = crate::core::model::Variable::new("items", crate::core::model::VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        let mut view = Node::new(Kind::PageView);
        let mut value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "items");
        value.ty = Some(crate::core::model::VarType::String);
        view.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        let id = view.id;
        p.pages[0].root.children.push(view);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("final items{id} = ")) && code.contains(&format!("return List<Widget>.generate(items{id}.length, (itemIndex) {{")), "{code}");
        assert!(code.contains("count: (((items) as List? ?? const [])).length,"), "{code}");
    }
}
