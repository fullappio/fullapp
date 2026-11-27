use crate::export::codegen::{Gen, dart_str, esc, scroll_controller};
use crate::core::dart::Call;
use crate::core::model::{DragHandle, Kind, Node, Project, SeparatorType, Trigger, VarType};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, choice_from, choice_value, from};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ListView,
    label: "ListView",
    new: new_props,
    children: Vec::new,
    dropped: super::list_view::palette_defaults,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Items along an axis, separated by spacing or by a component; its children may be generated from a list (then reorderable, or scrolled to an index). Axis, Shrink Wrap, Primary, Reverse and Scroll Physics are the Additional Properties fields scrollDirection (vertical / horizontal), shrinkWrap, primary, reverse and physics (a ScrollPhysics class or Default).",
    props: &PROPS,
    rules: super::rules::multi_child,
    icon: super::WidgetIcon::new("material", '\u{f8b6}'),
    value: None,
    triggers: &[crate::core::model::Trigger::OnTap, crate::core::model::Trigger::OnDoubleTap, crate::core::model::Trigger::OnLongPress, crate::core::model::Trigger::OnReorder, crate::core::model::Trigger::OnScrolledToEnd, crate::core::model::Trigger::OnScrolledToStart, crate::core::model::Trigger::OnScrollDirectionChanged],
    advanced: &super::list_view::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.spacing_mut() = 8.0;
}

const SEPARATORS: [(SeparatorType, &str); 2] = [(SeparatorType::Spacing, "spacing"), (SeparatorType::Component, "component")];

const SEPARATOR_NAMES: &[&str] = &["spacing", "component"];

const DRAG_HANDLES: [(DragHandle, &str); 3] = [(DragHandle::Default, "default"), (DragHandle::EntireItem, "entireItem"), (DragHandle::Custom, "custom")];

const DRAG_HANDLE_NAMES: &[&str] = &["default", "entireItem", "custom"];

const EMPTY_TYPES: &[(&str, &str)] = &[("Component", "component"), ("Image", "image")];

const EMPTY_TYPE_NAMES: &[&str] = &["component", "image"];

fn named<T: Copy>(prop: &str, table: &[(T, &str)], v: Value) -> Result<T, String> {
    let s: String = from(prop, v)?;
    table.iter().find(|(_, name)| *name == s).map(|(value, _)| *value)
        .ok_or_else(|| format!("\"{prop}\" is one of {}", table.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

fn name_of<T: PartialEq>(table: &[(T, &'static str)], value: T) -> &'static str {
    table.iter().find(|(v, _)| *v == value).map_or(table[0].1, |(_, name)| *name)
}

fn component_value(id: u64) -> Value {
    if id == 0 { Value::Null } else { json!(id) }
}

fn set_component(name: &str, v: Value) -> Result<u64, String> {
    Ok(from::<Option<u64>>(name, v)?.unwrap_or(0))
}

static PROPS: [PropSpec; 20] = [
    PropSpec { name: "separatorType", label: "List Separator Type", ty: PropType::Choice(SEPARATOR_NAMES), optional: false,
        help: "what separates the items: the spacing, or separatorComponent; a reorderable list has none", binding: None, fields: &["list_view.separator"],
        get: |p| json!(name_of(&SEPARATORS, p.list_view().separator)), set: |p, v| { p.list_view_mut().separator = named("separatorType", &SEPARATORS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorComponent", label: "Component Name", ty: PropType::Integer, optional: true,
        help: "the id of the component between two items, while separatorType is component; null for none", binding: None, fields: &["list_view.separator_component"],
        get: |p| component_value(p.list_view().separator_component), set: |p, v| { p.list_view_mut().separator_component = set_component("separatorComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorWidth", label: "Width", ty: PropType::Number, optional: true,
        help: "the separator component's width; null for its own", binding: Some("separator_width"), fields: &["list_view.separator_width"],
        get: |p| json!(p.list_view().separator_width), set: |p, v| { p.list_view_mut().separator_width = from("separatorWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorHeight", label: "Height", ty: PropType::Number, optional: true,
        help: "the separator component's height; null for its own", binding: Some("separator_height"), fields: &["list_view.separator_height"],
        get: |p| json!(p.list_view().separator_height), set: |p, v| { p.list_view_mut().separator_height = from("separatorHeight", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "the space between two items (a SizedBox along the axis) while separatorType is spacing", ..super::flex::SPACING }.with_ff("listView.listSpacing.spacingValue"),
    PropSpec { help: "the spacing as the list's padding before the first item and after the last too (not with a component separator)", ..super::flex::APPLY_TO_START_END }.with_ff("listView.listSpacing.applyStartEndSpace"),
    PropSpec { help: "the list's padding before the first item, while applyToStartEnd is off; null for none", ..super::flex::START_SPACING }.with_ff("listView.listSpacing.startSpacingValue"),
    PropSpec { help: "the list's padding after the last item, while applyToStartEnd is off; null for none", ..super::flex::END_SPACING }.with_ff("listView.listSpacing.endSpacingValue"),
    PropSpec { name: "startAtEnd", label: "Start at End", ty: PropType::Bool, optional: false,
        help: "opens scrolled to its end (one jump once built), the items in their order; not on an infinite-scroll list nor on a Scroll To Index target", binding: None,
        fields: &["list_view.start_at_end"], get: |p| json!(p.list_view().start_at_end), set: |p, v| { p.list_view_mut().start_at_end = from("startAtEnd", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "reorderable", label: "Reorderable", ty: PropType::Bool, optional: false,
        help: "items reordered by dragging (ReorderableListView.builder), its On Reorder actions reading Old / New Index; needs generated children, not with infinite scroll", binding: None,
        fields: &["list_view.reorderable"], get: |p| json!(p.list_view().reorderable), set: |p, v| { p.list_view_mut().reorderable = from("reorderable", v)?; Ok(()) }, ff: Some("listView.reorderable"), dart: None },
    PropSpec { name: "dragHandle", label: "Drag Handle", ty: PropType::Choice(DRAG_HANDLE_NAMES), optional: false,
        help: "how a reorderable item is grabbed: default (Flutter's drag handles), entireItem (anywhere on it), custom (dragHandleComponent at its end)", binding: None,
        fields: &["list_view.drag_handle"], get: |p| json!(name_of(&DRAG_HANDLES, p.list_view().drag_handle)), set: |p, v| { p.list_view_mut().drag_handle = named("dragHandle", &DRAG_HANDLES, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "dragHandleComponent", label: "Component Name", ty: PropType::Integer, optional: true,
        help: "the id of the component used as the drag handle, while dragHandle is custom; null for none", binding: None, fields: &["list_view.drag_component"],
        get: |p| component_value(p.list_view().drag_component), set: |p, v| { p.list_view_mut().drag_component = set_component("dragHandleComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "showEmptyListWidget", label: "Show Empty List Widget", ty: PropType::Bool, optional: false,
        help: "a generated list shows emptyListWidgetType while its list is empty", binding: None, fields: &["list_view.show_empty"],
        get: |p| json!(p.list_view().show_empty), set: |p, v| { p.list_view_mut().show_empty = from("showEmptyListWidget", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListWidgetType", label: "Widget Type", ty: PropType::Choice(EMPTY_TYPE_NAMES), optional: true,
        help: "the Empty List Widget: emptyListComponent or emptyListImage; null is component", binding: None, fields: &["list_view.empty_kind"],
        get: |p| if p.list_view().empty_kind.is_empty() { Value::Null } else { choice_value(EMPTY_TYPES, &p.list_view().empty_kind) },
        set: |p, v| { p.list_view_mut().empty_kind = if v.is_null() { String::new() } else { choice_from("emptyListWidgetType", EMPTY_TYPES, v)? }; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListComponent", label: "Select Component", ty: PropType::Integer, optional: true,
        help: "the id of the component shown while the list is empty; null for none", binding: None, fields: &["list_view.empty_component"],
        get: |p| component_value(p.list_view().empty_component), set: |p, v| { p.list_view_mut().empty_component = set_component("emptyListComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListImage", label: "Image Path", ty: PropType::Text, optional: false,
        help: "the image shown while the list is empty: a URL or an asset path", binding: None, fields: &["list_view.empty_image"],
        get: |p| json!(p.list_view().empty_image), set: |p, v| { p.list_view_mut().empty_image = from("emptyListImage", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListViewInBuilder", label: "View in UI Builder", ty: PropType::Bool, optional: false,
        help: "the canvas shows the Empty List Widget instead of the items", binding: None, fields: &["list_view.empty_view_in_builder"],
        get: |p| json!(p.list_view().empty_view_in_builder), set: |p, v| { p.list_view_mut().empty_view_in_builder = from("emptyListViewInBuilder", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListWidth", label: "Width", ty: PropType::Number, optional: true,
        help: "the Empty List Widget's width (a SizedBox); null for its own", binding: None, fields: &["list_view.empty_width"],
        get: |p| json!(p.list_view().empty_width), set: |p, v| { p.list_view_mut().empty_width = from("emptyListWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListHeight", label: "Height", ty: PropType::Number, optional: true,
        help: "the Empty List Widget's height (a SizedBox); null for its own", binding: None, fields: &["list_view.empty_height"],
        get: |p| json!(p.list_view().empty_height), set: |p, v| { p.list_view_mut().empty_height = from("emptyListHeight", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListCenter", label: "Center Component", ty: PropType::Bool, optional: false,
        help: "the Empty List Widget in a Center", binding: None, fields: &["list_view.empty_center"],
        get: |p| json!(p.list_view().empty_center), set: |p, v| { p.list_view_mut().empty_center = from("emptyListCenter", v)?; Ok(()) }, ff: None, dart: None },
];

pub const ADVANCED: [super::Field; 5] = [
    super::Field::new("scrollDirection", "Axis", VarType::String, "vertical", &["vertical", "horizontal"], "Axis"),
    super::Field::new("reverse", "Reverse", VarType::Boolean, "false", &[], ""),
    super::Field::new("shrinkWrap", "Shrink Wrap", VarType::Boolean, "true", &[], ""),
    super::Field::new("primary", "Primary", VarType::Boolean, "false", &[], ""),
    super::Field::new("physics", "Scroll Physics", VarType::String, "Default", &["Default", "ClampingScrollPhysics", "BouncingScrollPhysics", "NeverScrollableScrollPhysics", "AlwaysScrollableScrollPhysics"], "constructor"),
];

pub(crate) const PHYSICS: [(&str, &str); 5] = [("Default", "Default"), ("ClampingScrollPhysics", "Clamping"), ("BouncingScrollPhysics", "Bouncing"), ("NeverScrollableScrollPhysics", "Never Scrollable"), ("AlwaysScrollableScrollPhysics", "Always Scrollable")];

pub fn written_default(key: &str) -> Option<&'static str> {
    match key {
        "primary" => Some("false"),
        "scrollDirection" => Some("Axis.vertical"),
        _ => None,
    }
}

fn positioned_code(code: &str) -> bool {
    match (code.find("ScrollablePositionedList."), code.find(Kind::ListView.dart_name())) {
        (Some(positioned), Some(list)) => positioned < list,
        (positioned, _) => positioned.is_some(),
    }
}

pub fn advanced_left_out(key: &str, code: &str) -> bool {
    key == "primary" && positioned_code(code)
}

pub fn constructor(code: &str) -> &'static str {
    if positioned_code(code) { "ScrollablePositionedList." } else { Kind::ListView.dart_name() }
}

pub fn palette_defaults(node: &mut Node) {
    *node.props.spacing_mut() = 0.0;
    crate::widget::field::write(&mut node.props, "primary", crate::core::bindings::Input::literal(VarType::Boolean, "true"));
}

pub(crate) fn component_name(components: &[(u64, String)], id: u64) -> String {
    components.iter().find(|(cid, _)| *cid == id).map(|(_, name)| name.clone()).unwrap_or_default()
}

pub fn issues(p: &Project, n: &Node) -> Vec<(u8, String)> {
    if n.kind != Kind::ListView {
        return vec![];
    }
    let lv = n.props.list_view();
    let dynamic = n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some());
    let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);
    let mut v = vec![];
    let mut error = |text: &str| v.push((2, text.to_string()));
    if lv.reorderable && paginated {
        error("Reorderable List View cannot use Infinite Scrolling.");
    }
    if lv.start_at_end && paginated {
        error("Start at End isn't supported on infinite-scrolling lists.");
    }
    if lv.reorderable && !dynamic {
        error("Reorderable List View must have dynamic children.");
    }
    if lv.reorderable && lv.drag_handle == DragHandle::Custom {
        if lv.drag_component == 0 {
            error("Custom drag handle requires a component to be selected.");
        } else if p.component(lv.drag_component).is_none() {
            error("ListView's drag handle is set to a non-existent component.");
        }
    }
    let shrink_wraps = crate::widget::field::of(&n).get("shrinkWrap").map_or(true, |input| input.variable.is_none() && input.value == "true");
    if dynamic && shrink_wraps {
        v.push((0, format!("Go to {}.", n.display_name())));
    }
    if !lv.reorderable && lv.separator == SeparatorType::Component {
        if lv.separator_component == 0 {
            v.push((2, "List View separator requires a component to be selected.".into()));
        } else if p.component(lv.separator_component).is_none() {
            v.push((2, "ListView's separator is set to a non-existent component.".into()));
        }
    }
    v
}

const SCROLL_EDGE_THRESHOLD: &str = "50.0";

const SCROLL_OFFSET_REBUILD_THRESHOLD: &str = "120.0";

pub fn imports_scroll_direction(root: &Node) -> bool {
    let mut found = uses_scroll_direction_trigger(root);
    root.walk(&mut |n| found |= n.kind == Kind::ListView && crate::editor::data::variable_sources::root_reads(root, n.id, &["_ScrollDirection_"]));
    found
}

pub fn uses_scroll_direction_trigger(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::ListView && n.flows.iter().any(|f| f.trigger == Trigger::OnScrollDirectionChanged))
}

pub fn starts_at_end_as_plain_list(project: &Project, n: &Node) -> bool {
    n.kind == Kind::ListView
        && n.props.list_view().start_at_end
        && !n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll)
        && !crate::action::uses_positioned_list(project, n)
}

fn primary(n: &Node) -> bool {
    crate::widget::field::of(&n).get("primary").is_some_and(|input| input.variable.is_some() || input.value == "true")
}

fn controlled(project: &Project, n: &Node) -> bool {
    starts_at_end_as_plain_list(project, n) || crate::action::scroll_targets(project).contains(&n.id.to_string())
}

fn padding_code(g: &Gen, n: &Node) -> String {
    let p = &n.props;
    let lv = p.list_view();
    let horizontal = crate::core::model::list_horizontal(n);
    if lv.apply_to_start_end && crate::core::model::list_separator_component(g.project, n).is_none() {
        if p.spacing() <= 0.0 && !p.bindings.contains_key("spacing") {
            return "EdgeInsets.zero".into();
        }
        return format!("EdgeInsets.symmetric({}: {:.1})", if horizontal { "horizontal" } else { "vertical" }, g.number(p, "spacing", p.spacing()));
    }
    let bound = |key: &str| crate::core::bindings::dart_value(g.project, p, key).map(|v| format!("({v}).toDouble()"));
    let (start_var, end_var) = (bound("start_spacing"), bound("end_spacing"));
    if lv.start_spacing.is_none() && lv.end_spacing.is_none() && start_var.is_none() && end_var.is_none() {
        return "EdgeInsets.zero".into();
    }
    let value = |var: &Option<String>, v: Option<f32>, on: bool| if !on { "0".to_string() } else if let Some(e) = var { e.clone() } else { v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "0".into()) };
    format!("EdgeInsets.fromLTRB({}, {}, {}, {})", value(&start_var, lv.start_spacing, horizontal), value(&start_var, lv.start_spacing, !horizontal), value(&end_var, lv.end_spacing, horizontal), value(&end_var, lv.end_spacing, !horizontal))
}

fn separator_code(g: &Gen, n: &Node) -> Option<String> {
    let p = &n.props;
    if p.list_view().reorderable {
        return None;
    }
    if let Some(component) = crate::core::model::list_separator_component(g.project, n) {
        let dimension = |key: &str, v: Option<f32>| match crate::core::bindings::dart_value(g.project, p, key) {
            Some(var) => format!("({var}).toDouble()"),
            None => v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into()),
        };
        return Some(format!("SizedBox(width: {}, height: {}, child: {}({}))", dimension("separator_width", p.list_view().separator_width), dimension("separator_height", p.list_view().separator_height),
            g.names.component_class(&component.name), super::component_ref::default_args(component)));
    }
    (p.spacing() > 0.0 || p.bindings.contains_key("spacing"))
        .then(|| format!("SizedBox({}: {:.1})", if crate::core::model::list_horizontal(n) { "width" } else { "height" }, g.number(p, "spacing", p.spacing())))
}

fn empty_list_widget_code(g: &mut Gen, n: &Node) -> Option<(String, String)> {
    if !n.props.list_view().show_empty { return None; }
    let (list, _) = g.dynamic_items(n)?;
    Some((list, empty_widget(g, n)?))
}

pub(super) fn empty_widget(g: &mut Gen, n: &Node) -> Option<String> {
    let lv = n.props.list_view();
    if !lv.show_empty { return None; }
    let mut widget = if lv.empty_kind == "Image" {
        let source = lv.empty_image.trim();
        if source.is_empty() { return None; }
        if crate::render::media::is_remote(source) { format!("Image.network({})", crate::setting::platform_settings::web_image_url(g.project, &dart_str(source))) } else { format!("Image.asset('{}')", esc(&crate::render::media::export_path(source))) }
    } else {
        g.project.component(lv.empty_component)?;
        let mut node = Node::new(Kind::ComponentRef);
        *node.props.component_mut() = lv.empty_component;
        node.inspector.component_arguments = lv.empty_args.clone();
        let start = g.out.len();
        g.node(&node, 0);
        g.out.split_off(start).trim().trim_end_matches(',').to_string()
    };
    if lv.empty_width.is_some() || lv.empty_height.is_some() {
        let dim = |v: Option<f32>| v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
        widget = format!("SizedBox(width: {}, height: {}, child: {widget})", dim(lv.empty_width), dim(lv.empty_height));
    }
    if lv.empty_center { widget = format!("Center(child: {widget})"); }
    Some(widget)
}

pub(crate) enum Body {
    Plain,
    Reorderable(String, String),
    Positioned(String, String),
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let body = match g.dynamic_items(n) {
        Some((list, item)) if crate::action::uses_positioned_list(g.project, n) => Body::Positioned(list, item),
        Some((list, item)) if n.props.list_view().reorderable => Body::Reorderable(list, item),
        _ => Body::Plain,
    };
    match empty_list_widget_code(g, n) {
        Some((list, widget)) => {
            let body = g.block(ind + 1, |g, at| {
                g.line(at, &format!("if (({list}).isEmpty) {{"));
                g.line(at + 1, &format!("return ({widget});"));
                g.line(at, "}");
                g.line(at, "return");
                let c = scroll_listener(g, n, at, &body).statement("");
                g.call(&c, at);
            });
            Call::new("Builder").function("builder: (context)", body)
        }
        None => scroll_listener(g, n, ind, &body),
    }
}

pub(crate) fn build(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    match body {
        Body::Plain => plain_list(g, n, ind),
        Body::Reorderable(list, item) => reorderable_list(g, n, ind, list, item),
        Body::Positioned(list, item) => positioned_with_positions(g, n, ind, list, item),
    }
}

fn plain_list(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let sep = separator_code(g, n);
    let c = Call::new("ListView")
        .arg_if(controlled(g.project, n), "controller", || scroll_controller(n.id))
        .arg("padding", padding_code(g, n))
        .arg_if(!primary(n), "primary", || "false".into())
        .arg("shrinkWrap", "true")
        .arg("scrollDirection", "Axis.vertical");
    c.children(g.children_block(n, ind, sep))
}

fn scroll_listener(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    let project = g.project;
    let has = |trigger: Trigger| n.flows.iter().any(|f| f.trigger == trigger && !f.actions.is_empty());
    let positioned = crate::action::uses_positioned_list(project, n);
    let reads_pixels = !positioned && crate::editor::data::variable_sources::list_reads(project, n.id, &crate::editor::data::variable_sources::PIXEL_STATES);
    let reads_direction = crate::editor::data::variable_sources::list_reads(project, n.id, &["_ScrollDirection_"]);
    let (offset, max_extent, rebuilt) = (format!("_scrollOffsets['{}']", n.id), format!("_scrollMaxExtents['{}']", n.id), format!("_scrollOffsetsRebuilt['{}']", n.id));
    let at = if reads_pixels { ind + 2 } else { ind };
    let listened = has(Trigger::OnScrolledToEnd) || has(Trigger::OnScrolledToStart) || has(Trigger::OnScrollDirectionChanged) || reads_pixels || reads_direction;
    let mut c = if !listened {
        wrapped(g, n, at, body)
    } else {
        let locals = |body: &str| {
            let mut lines = vec![];
            if body.contains("scrollPixels") {
                lines.push(format!("final scrollPixels = {};", if positioned { "0.0" } else { "notification.metrics.pixels" }));
            }
            if body.contains("scrollMaxExtent") {
                lines.push(format!("final scrollMaxExtent = {};", if positioned { "0.0" } else { "notification.metrics.maxScrollExtent" }));
            }
            lines
        };
        let on_notification = g.block(at + 1, |g, a| {
            g.line(a, "onNotification: (notification) {");
            if reads_pixels {
                g.line(a + 1, "if (notification is ScrollUpdateNotification && notification.depth == 0) {");
                g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
                g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
                g.line(a + 2, &format!("if ((({offset} ?? 0.0) - ({rebuilt} ?? 0.0)).abs() >= {SCROLL_OFFSET_REBUILD_THRESHOLD}) {{"));
                g.line(a + 3, &format!("{rebuilt} = {offset} ?? 0.0;"));
                g.line(a + 3, "safeSetState(() {});");
                g.line(a + 2, "}");
                g.line(a + 1, "}");
                g.line(a + 1, "if (notification is ScrollEndNotification && notification.depth == 0) {");
                g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
                g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
                g.line(a + 2, &format!("{rebuilt} = {offset} ?? 0.0;"));
                g.line(a + 2, "safeSetState(() {});");
                g.line(a + 1, "}");
            }
            if reads_direction {
                let field = format!("_scrollDirections['{}']", n.id);
                g.line(a + 1, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction.{scroll_direction_getter} != {field}) {{", scroll_direction_getter = g.names.scroll_direction_getter));
                g.line(a + 2, &format!("safeSetState(() => {field} = notification.direction.{scroll_direction_getter});", scroll_direction_getter = g.names.scroll_direction_getter));
                g.line(a + 1, "}");
            }
            let threshold = SCROLL_EDGE_THRESHOLD;
            for (trigger, condition) in [
                (Trigger::OnScrolledToEnd, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= {threshold} && notification.metrics.extentAfter <= notification.metrics.extentBefore")),
                (Trigger::OnScrolledToStart, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentBefore <= {threshold} && notification.metrics.extentBefore < notification.metrics.extentAfter")),
            ] {
                if !has(trigger) {
                    continue;
                }
                let body = g.callback_body(n, &[trigger], "");
                g.line(a + 1, &format!("if ({condition}) {{"));
                for local in locals(&body) {
                    g.line(a + 2, &local);
                }
                g.line(a + 2, "(() async {");
                g.out.push_str(&body);
                g.line(a + 2, "})();");
                g.line(a + 1, "}");
            }
            if has(Trigger::OnScrollDirectionChanged) {
                let last = format!("_scrollLastDirections['{}']", n.id);
                let body = g.callback_body(n, &[Trigger::OnScrollDirectionChanged], "");
                g.line(a + 1, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != {last}) {{"));
                g.line(a + 2, &format!("{last} = notification.direction;"));
                if body.contains("scrollDirection") {
                    g.line(a + 2, &g.names.apply("final scrollDirection = notification.direction.«scroll_direction_getter»;"));
                }
                g.line(a + 2, "(() async {");
                g.out.push_str(&body);
                g.line(a + 2, "})();");
                g.line(a + 1, "}");
            }
            g.line(a + 1, "return false;");
            g.line(a, "},");
        });
        let child = wrapped(g, n, at + 2, body);
        Call::new("NotificationListener<ScrollNotification>").arg_block(on_notification).child_line(child)
    };
    if reads_pixels {
        let metrics = g.block(ind + 1, |g, a| {
            g.line(a, "onNotification: (notification) {");
            g.line(a + 1, &format!("if (notification.depth == 0 && (({offset} ?? 0.0) != notification.metrics.pixels || ({max_extent} ?? 0.0) != notification.metrics.maxScrollExtent)) {{"));
            g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
            g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
            g.line(a + 2, &format!("{rebuilt} = {offset} ?? 0.0;"));
            g.line(a + 2, "safeSetState(() {});");
            g.line(a + 1, "}");
            g.line(a + 1, "return false;");
            g.line(a, "},");
        });
        c = Call::new("NotificationListener<ScrollMetricsNotification>").arg_block(metrics).child_line(c);
    }
    c
}

fn wrapped(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    if !starts_at_end_as_plain_list(g.project, n) {
        return build(g, n, ind, body);
    }
    let controller = format!("_scrollControllers['{}']", n.id);
    let applied = format!("_startAtEndApplied['{}']", n.id);
    let builder = g.block(ind + 1, |g, at| {
        g.line(at, "builder: (context) {");
        g.line(at + 1, "WidgetsBinding.instance.addPostFrameCallback((_) {");
        g.line(at + 2, &format!("if (true && !({applied} ?? false) && ({controller}?.hasClients ?? false)) {{"));
        g.line(at + 3, &format!("{applied} = true;"));
        g.line(at + 3, &format!("{controller}!.jumpTo({controller}!.position.maxScrollExtent);"));
        g.line(at + 2, "}");
        g.line(at + 1, "});");
        g.line(at + 1, "return");
        let c = build(g, n, at + 2, body).statement("");
        g.call(&c, at + 2);
        g.line(at, "},");
    });
    Call::new("Builder").arg_block(builder)
}

fn reorderable_list(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    let lv = n.props.list_view();
    let template = &n.children[0];
    let index = format!("{variable}Index");
    let project = g.project;
    let body = g.block(ind + 1, |g, at| {
        g.line(at, &format!("final items{} = {list};", n.id));
        let item_builder = g.block(at + 1, |g, a| {
            g.line(a, &format!("itemBuilder: (context, {index}) {{"));
            g.line(a + 1, &format!("final {variable} = items{}[{index}];", n.id));
            let key = format!("ValueKey(\"{}\" + '_' + {index}.toString())", template.id);
            let handle = project.component(lv.drag_component).filter(|_| lv.drag_handle == DragHandle::Custom);
            let item = if let Some(component) = handle {
                let grip = Call::new("ReorderableDragStartListener").arg("index", index.clone())
                    .arg("child", format!("{}({})", g.names.component_class(&component.name), super::component_ref::default_args(component)));
                let mouse = Call::new("MouseRegion").arg("cursor", "SystemMouseCursors.grab").arg_call("child", grip);
                let align = Call::new("Align").arg("alignment", "AlignmentDirectional.centerEnd").arg_call("child", mouse);
                let handle = Call::new("Positioned.fill").arg_call("child", align);
                let children = g.block(a + 2, |g, c| {
                    g.line(c, "children: [");
                    g.node(template, c + 1);
                    g.call(&handle, c + 1);
                    g.line(c, "],");
                });
                Call::new("Stack").arg("key", key).arg_block(children)
            } else if lv.drag_handle == DragHandle::EntireItem {
                let listener = Call::new("ReorderableDragStartListener").arg("index", index.clone());
                let listener = match g.child_block(n, a + 2) { Some(child) => listener.children(child), None => listener };
                Call::new("MouseRegion").arg("key", key).arg("cursor", "SystemMouseCursors.grab").arg_call("child", listener)
            } else {
                let container = Call::new("Container").arg("key", key);
                match g.child_block(n, a + 1) { Some(child) => container.children(child), None => container }
            };
            g.call(&item.statement("return "), a + 1);
            g.line(a, "},");
        });
        let reorder = g.callback_body(n, &[Trigger::OnReorder], "");
        let on_reorder = g.block(at + 1, |g, a| {
            g.line(a, "onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {");
            g.out.push_str(&reorder);
            g.line(a, "},");
        });
        let c = Call::new("ReorderableListView.builder")
            .arg("padding", padding_code(g, n))
            .arg_if(!primary(n), "primary", || "false".into())
            .arg("shrinkWrap", "true")
            .arg("scrollDirection", "Axis.vertical")
            .arg_if(controlled(project, n), "scrollController", || scroll_controller(n.id))
            .arg("proxyDecorator", "(Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child)")
            .arg_if(lv.drag_handle != DragHandle::Default, "buildDefaultDragHandles", || "false".into())
            .arg("itemCount", format!("items{}.length", n.id))
            .arg_block(item_builder)
            .arg_block(on_reorder)
            .statement("return ");
        g.call(&c, at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

fn positioned_list(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    let separator = separator_code(g, n);
    let body = g.block(ind + 1, |g, at| {
        g.line(at, &format!("final items{} = {list};", n.id));
        let item_builder = g.block(at + 1, |g, a| {
            g.line(a, &format!("itemBuilder: (context, {variable}Index) {{"));
            let item = g.out.len();
            g.line(a + 1, &format!("final {variable} = items{}[{variable}Index];", n.id));
            g.line(a + 1, "return [");
            g.collection_node(&n.children[0], a + 2);
            g.allow_unused_item(item, a + 1, variable);
            g.line(a + 1, "].first;");
            g.line(a, "},");
        });
        let mut c = Call::new(if separator.is_some() { "ScrollablePositionedList.separated" } else { "ScrollablePositionedList.builder" })
            .arg("itemScrollController", format!("_itemScrollControllers['{}'] ??= ItemScrollController()", n.id))
            .arg("itemPositionsListener", format!("_itemPositionsListeners['{}'] ??= ItemPositionsListener.create()", n.id))
            .arg("padding", padding_code(g, n))
            .arg("shrinkWrap", "true")
            .arg("scrollDirection", "Axis.vertical")
            .arg("itemCount", format!("items{}.length", n.id));
        if let Some(separator) = &separator {
            c = c.arg("separatorBuilder", format!("(_, __) => {separator}"));
        }
        g.call(&c.arg_block(item_builder).statement("return "), at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

fn positioned_with_positions(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    if !crate::editor::data::variable_sources::list_reads(g.project, n.id, &crate::editor::data::variable_sources::ITEM_STATES) {
        return positioned_list(g, n, ind, list, variable);
    }
    let id = n.id;
    let (attached, listener) = (format!("_itemPositionsAttached['{id}']"), format!("_itemPositionsListeners['{id}']"));
    let (first, last, visible) = (format!("_firstVisibleIndexes['{id}']"), format!("_lastVisibleIndexes['{id}']"), format!("_visibleIndexes['{id}']"));
    let builder = g.block(ind + 1, |g, at| {
        g.line(at, "builder: (context) {");
        g.line(at + 1, &format!("if (!({attached} ?? false)) {{"));
        g.line(at + 2, &format!("{attached} = true;"));
        g.line(at + 2, &format!("({listener} ??= ItemPositionsListener.create()).itemPositions.addListener(() {{"));
        g.line(at + 3, &format!("final positions = {listener}!.itemPositions.value;"));
        g.line(at + 3, "if (positions.isEmpty) {");
        g.line(at + 4, &format!("if (({visible} ?? <int>[]).isNotEmpty) {{"));
        g.line(at + 5, "safeSetState(() {");
        g.line(at + 6, &format!("{first} = 0;"));
        g.line(at + 6, &format!("{last} = 0;"));
        g.line(at + 6, &format!("{visible} = [];"));
        g.line(at + 5, "});");
        g.line(at + 4, "}");
        g.line(at + 4, "return;");
        g.line(at + 3, "}");
        g.line(at + 3, "final indexes = positions.map((position) => position.index).toList()..sort();");
        g.line(at + 3, &format!("if (indexes.length == ({visible} ?? <int>[]).length && indexes.first == ({first} ?? 0) && indexes.last == ({last} ?? 0)) {{"));
        g.line(at + 4, "return;");
        g.line(at + 3, "}");
        g.line(at + 3, "safeSetState(() {");
        g.line(at + 4, &format!("{first} = indexes.first;"));
        g.line(at + 4, &format!("{last} = indexes.last;"));
        g.line(at + 4, &format!("{visible} = indexes;"));
        g.line(at + 3, "});");
        g.line(at + 2, "});");
        g.line(at + 1, "}");
        g.line(at + 1, "return");
        let c = positioned_list(g, n, at + 2, list, variable).statement("");
        g.call(&c, at + 2);
        g.line(at, "},");
    });
    Call::new("Builder").arg_block(builder)
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Component, DragHandle, Kind, Node, Project, SeparatorType, VarType};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ListView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["separatorType"]["default"], json!("spacing"));
        assert_eq!(props["separatorType"]["choices"], json!(["spacing", "component"]));
        assert_eq!(props["separatorComponent"]["default"], Value::Null);
        assert_eq!(props["separatorComponent"]["nullable"], json!(true));
        assert_eq!(props["spacing"]["default"], json!(8.0));
        assert_eq!(props["spacing"]["bindable"], json!("spacing"));
        assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
        assert_eq!(props["endSpacing"]["bindable"], json!("end_spacing"));
        assert_eq!(props["dragHandle"]["choices"], json!(["default", "entireItem", "custom"]));
        assert_eq!(props["reorderable"]["default"], json!(false));
        assert_eq!(props["emptyListWidgetType"]["default"], Value::Null);
        assert_eq!(props["emptyListWidgetType"]["choices"], json!(["component", "image"]));
        assert_eq!((&props["separatorWidth"]["bindable"], &props["separatorHeight"]["bindable"]), (&json!("separator_width"), &json!("separator_height")));
        let description = schema["description"].as_str().unwrap();
        for field in ["scrollDirection", "shrinkWrap", "primary", "reverse", "physics"] {
            assert!(description.contains(field), "{field}");
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Lists");
        let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        let (divider, grip) = (crate::core::model::new_id(), crate::core::model::new_id());
        p.components.push(Component { id: divider, name: "ItemDivider".into(), root: Node::new(Kind::Container) });
        p.components.push(Component { id: grip, name: "Grip".into(), root: Node::new(Kind::Container) });
        let generated = |n: &mut Node| {
            let mut value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "items");
            value.ty = Some(VarType::String);
            n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        };
        let separated = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let mut reorderable = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        generated(&mut reorderable);
        let mut empty = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        generated(&mut empty);
        let (sid, rid, eid) = (separated.id, reorderable.id, empty.id);
        p.pages[0].root.children = vec![separated, reorderable, empty];
        let set = |p: &mut Project, id: u64, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, sid, json!({ "separatorType": "component", "separatorComponent": divider, "separatorHeight": 12, "applyToStartEnd": true, "spacing": 6 })).unwrap();
        set(&mut p, rid, json!({ "reorderable": true, "dragHandle": "custom", "dragHandleComponent": grip, "startAtEnd": true })).unwrap();
        set(&mut p, eid, json!({ "showEmptyListWidget": true, "emptyListWidgetType": "image", "emptyListImage": "https://example.com/e.png", "emptyListHeight": 80,
            "emptyListCenter": true, "startSpacing": 10, "endSpacing": 4 })).unwrap();
        let lv = p.pages[0].root.find(sid).unwrap().props.list_view().clone();
        assert_eq!((lv.separator, lv.separator_component, lv.separator_width, lv.separator_height, lv.apply_to_start_end), (SeparatorType::Component, divider, None, Some(12.0), true));
        let lv = p.pages[0].root.find(rid).unwrap().props.list_view().clone();
        assert_eq!((lv.reorderable, lv.drag_handle, lv.drag_component, lv.start_at_end), (true, DragHandle::Custom, grip, true));
        let lv = p.pages[0].root.find(eid).unwrap().props.list_view().clone();
        assert_eq!((lv.show_empty, lv.empty_kind.as_str(), lv.empty_height, lv.empty_center), (true, "Image", Some(80.0), true));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("].divide(SizedBox(width: null, height: 12.0, child: ItemDivider())),"), "{code}");
        assert!(code.contains("return ReorderableListView.builder(") && code.contains("child: Grip(),") && code.contains("buildDefaultDragHandles: false,"), "{code}");
        assert!(code.contains(&format!("_startAtEndApplied['{rid}'] = true;")) && code.contains(&format!("scrollController: _scrollControllers['{rid}'] ??= ScrollController(),")), "{code}");
        assert!(code.contains("return (Center(child: SizedBox(width: null, height: 80.0, child: Image.network('https://example.com/e.png'))));"), "{code}");
        assert!(code.contains("padding: EdgeInsets.fromLTRB(0, 10.0, 0, 4.0),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(sid).unwrap());
        assert_eq!(view["props"]["separatorType"], json!("component"));
        assert_eq!(view["props"]["separatorComponent"], json!(divider));
        assert_eq!(view["props"]["spacing"], json!(6.0));
        assert!(!view["props"].as_object().unwrap().contains_key("list_view"), "{view}");
        set(&mut p, sid, json!({ "separatorComponent": null })).unwrap();
        set(&mut p, eid, json!({ "emptyListWidgetType": null })).unwrap();
        assert_eq!(p.pages[0].root.find(sid).unwrap().props.list_view().separator_component, 0);
        assert_eq!(p.pages[0].root.find(eid).unwrap().props.list_view().empty_kind, "");
        let e = set(&mut p, rid, json!({ "dragHandle": "grip" })).unwrap_err();
        assert!(e.contains("\"dragHandle\" is one of default, entireItem, custom"), "{e}");
        let e = set(&mut p, sid, json!({ "separatorType": "line" })).unwrap_err();
        assert!(e.contains("\"separatorType\" is one of spacing, component"), "{e}");
    }

    fn project() -> Project {
        let mut p = Project::blank("Lists");
        let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::core::model::Variable::new("value", VarType::Double, "4"));
        for (id, name) in [(4501, "ItemDivider"), (4502, "NoItems")] {
            p.components.push(Component { id, name: name.into(), root: Node::new(Kind::Container) });
        }
        p
    }

    fn generated(n: &mut Node) {
        n.children.truncate(1);
        let mut value = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "items");
        value.ty = Some(VarType::String);
        n.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    }

    #[test]
    fn separator_variables_empty_widget_and_primary() {
        let mut p = project();
        let bind = |n: &mut Node, key: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap()); };
        let texts = || vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        let mut separated = Node::new(Kind::ListView).kids(texts());
        separated.props.list_view_mut().separator = SeparatorType::Component;
        separated.props.list_view_mut().separator_component = 4501;
        bind(&mut separated, "separator_height");
        let mut reorderable = Node::new(Kind::ListView).kids(texts());
        generated(&mut reorderable);
        reorderable.props.list_view_mut().reorderable = true;
        reorderable.props.list_view_mut().show_empty = true;
        reorderable.props.list_view_mut().empty_component = 4502;
        let mut positioned = Node::new(Kind::ListView).kids(texts());
        generated(&mut positioned);
        positioned.props.list_view_mut().show_empty = true;
        positioned.props.list_view_mut().empty_component = 4502;
        let target = positioned.id;
        let mut outer = Node::new(Kind::ListView).kids(vec![positioned]);
        crate::widget::field::write(&mut outer.props, "primary", crate::core::bindings::Input::literal(VarType::Boolean, "true"));
        let mut call = crate::action::new_call(crate::action::def("scroll_to_index").unwrap());
        call.params.insert("widget".into(), target.to_string());
        let button = Node::new(Kind::Button).on_tap(crate::core::model::Action::Do(call));
        p.pages[0].root.children = vec![separated, reorderable, outer, button];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: null, height: (value).toDouble(), child: ItemDivider())"), "{code}");
        assert!(!code.contains("SizedBox(width: null, height: null, child:"), "{code}");
        assert_eq!(code.matches("return (NoItems());").count(), 2, "{code}");
        assert!(code.contains("primary: true,"), "{code}");
    }
}

pub const CUSTOM_HANDLE_ZONE: f32 = 48.0;
