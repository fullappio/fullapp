//! PageView in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! A PageView is PageViewCodeGen.internalGenerateCode (0x463644): a Container sized like the widget (width / height,
//! the common stored fields) holding a Stack of the PageView, in a Padding for its margin, and the
//! smooth_page_indicator dots in an Align (the import `smooth_page_indicator` prefixed, `PAGE_INDICATOR_IMPORT`, which
//! page_file / component_file add through crate::widgets::support; the package is named in its registry entry). Its
//! PageController lives in the page state (`_pageControllers`, crate::variable_sources), shared with the dots and with the Control Page View action
//! (actions.rs). Its children are its pages: each a PlaceholderWidget ("PageView Page") holding a Column (three on a
//! new PageView, WidgetSpec::children; the last page can't be deleted, FlowApp), written in a
//! KeepAliveWidgetWrapper with Keep Page State Alive. The On Page Swipe actions are onPageChanged, on the first line
//! (`PageView(onPageChanged: (value) async {`, the body at the margin), as the text rewrite it replaces wrote it.
//!
//! The "Active Page" selector (`active_page`, above Visibility) chooses the page the canvas shows; Carousel and
//! SwipeableStack share it.
//!
//! The panel's ⚙ (Initial Page Index, the indicator's colours, Dot Width / Height, Spacing, Expansion Factor, Border
//! Radius) are exported; generated children (Generate Dynamic Children) are one page a list item, the dots counting
//! them.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): a width or height from a variable is also a SizedBox around it.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::strip::{Strip, HALF};
use super::{color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, Trigger, VarType};
use egui::{vec2, FontId, Ui};
use serde_json::{json, Value};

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
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e917}'),
    value: None,
    triggers: &[crate::model::Trigger::OnPageSwipe],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::page_view::unwritten,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // round14/pageview: Width inf, Height 500.
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 500.0;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFPageViewClass.createDefaultPage (0xee8804) and FFCarouselClass.createDefaultChild
    // (0xee12b8): a Column wrapped in a PlaceholderWidget page (createPlaceholder
    // 0xd06574), three of them (defaultProto 0xee8484 / 0xee1010).
    (0..3).map(|_| super::tab_bar::default_tab_page()).collect()
}

/// The import of the dots, prefixed as PageViewCodeGen writes them.
pub const PAGE_INDICATOR_IMPORT: &str = "import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;";

/// Whether a tree holds a PageView showing its indicator (package smooth_page_indicator).
pub fn uses_page_indicator(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::PageView && n.props.page_view().show_indicator)
}

/// A switch, a number or a list of the PageView's settings (`page_view.<field>`).
macro_rules! view_value {
    ($name:literal, $label:literal, $ty:expr, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: false, help: $help, binding: $binding, fields: &[concat!("page_view.", stringify!($field))],
            get: |p| json!(p.page_view().$field), set: |p, v| { p.page_view_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A colour of the PageView's settings (null: none).
macro_rules! view_color {
    ($name:literal, $label:literal, $field:ident, $binding:expr, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: $binding, fields: &[concat!("page_view.", stringify!($field))],
            get: |p| color_value(&p.page_view().$field), set: |p, v| { p.page_view_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// The axis as the agent writes it (stored `vertical`), PageView's and CarouselOptions' scrollDirection.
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

/// The page the editor shows (spec "active_page", the "Active Page" selector), a Carousel's too.
pub(super) const ACTIVE_PAGE: PropSpec = spec_prop!("activePage", "Active Page", PropType::Integer, SpecValue::Number, "active_page", None,
    "the page the editor's canvas shows, 0 for the first; null: the first; not exported");

// Not `spacing` / `radius`: those stored fields are a layout's spacing and the widget's corner radius.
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

/// The Page View Properties section (FFPageViewClass.internalPropertyEditors 0xd6c26c), then Indicator Properties
/// (widgets/flutterflow/13-pageview).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [Section; 1] = [Section::Titled("Indicator Properties", "indicator dots alignment padding active inactive color dot width height spacing expansion radius outline", &[Row::Editor(Editor::Custom(indicator_panel))])];

/// "Active Page [Page 1]" above Visibility (13-pageview, 14-carousel, 20-swipeablestack/01-ajout): a head where
/// Visibility's would be, the list 26 under its ink, a rule 10 under the list; the page the canvas shows, kept in spec
/// "active_page" (taken out for the first).
pub fn active_page(ui: &mut Ui, n: &mut Node) {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(14.0);
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::hover());
    ui.painter().text(head.left_center(), egui::Align2::LEFT_CENTER, "Active Page", FontId::new(crate::right::SECTION_TITLE, crate::render::bold_family()), TEXT);
    ui.add_space(8.0);
    let (list, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::hover());
    let pages = n.children.len().max(1);
    let active: usize = n.props.spec.get("active_page").and_then(|v| v.parse().ok()).unwrap_or(0).min(pages - 1);
    let names: Vec<String> = (1..=pages).map(|i| format!("Page {i}")).collect();
    let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let active = crate::column_props::search_dropdown(ui, egui::Id::new(("active-page", n.id)), list, &options, active).unwrap_or(active);
    if active == 0 { n.props.spec.remove("active_page"); } else { n.props.spec.insert("active_page".into(), active.to_string()); }
    ui.add_space(10.0);
    crate::right::section_rule(ui);
}

/// Width | Height ⚙, Axis (its searchable list: Vertical, Horizontal), Allow swipe scrolling, Keep Page State Alive,
/// Update Page on Swipe, Margin, Initial Page Index ⚙ (13-pageview/02…03: the rows' inks 64, 70, 40, 40, 35 and 164
/// apart).
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let tokens = ctx.spacing_tokens;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.size_pair(ui, p, true);
    s.ink += 64.0;
    s.label(ui, s.x, "Axis", None, "");
    let v = p.page_view_mut();
    if let Some(i) = s.select(ui, "axis", &["Vertical", "Horizontal"], usize::from(!v.vertical)) { v.vertical = i == 0; }
    s.ink += 70.0;
    s.switch(ui, "Allow swipe scrolling", None, "Whether to allow the user to scroll the PageView by swiping.", &mut v.allow_swipe);
    s.ink += 40.0;
    s.switch(ui, "Keep Page State Alive", None, "Whether to keep each page's state alive when it is swiped off-screen, instead of rebuilding it when the user swipes back. This keeps things like form input and scroll position.", &mut v.keep_alive);
    s.ink += 40.0;
    s.switch(ui, "Update Page on Swipe", None, "Whether to update the pageview on a swipe action, which may be useful if you are displaying or otherwise using the current page index. For more fine-grained control on swipe, use the \"On Page Swipe\" trigger.", &mut v.update_on_swipe);
    s.ink += 35.0;
    let bar_x = s.x + 60.0;
    s.padding(ui, &["Margin"], "margin", bar_x, 22.0, &mut v.margin, tokens);
    s.ink += 164.0;
    s.label(ui, s.x, "Initial Page Index", Some(("initial_page_index", VarType::Integer)), "");
    s.integer(ui, s.x, HALF, Some("initial_page_index"), "initial", &mut v.initial_index);
    s.finish(ui, 60.0);
}

/// Indicator Properties (13-pageview/03…07): Show Indicator and, while shown, Indicator Alignment (X ⚙ | Y ⚙, the
/// reset and the 3 × 3 grid), Padding, Active | Inactive Color ⚙, Dot Width | Dot Height ⚙, Expansion Factor | Spacing
/// ⚙, Border Radius ⚙ and Outline.
fn indicator_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (theme, tokens) = (ctx.theme, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    let v = p.page_view_mut();
    s.switch(ui, "Show Indicator", None, "", &mut v.show_indicator);
    if !v.show_indicator { s.finish(ui, 30.0); return; }
    s.ink += 33.0;
    let r = s.label(ui, s.x, "Indicator Alignment", None, "Where to position the indicator within the page view.");
    let _ = r;
    s.ink += 23.0;
    let mut point = (v.indicator_x, v.indicator_y);
    if alignment(ui, &mut s, &mut point) { v.indicator_x = point.0; v.indicator_y = point.1; }
    s.ink += 128.0;
    let bar_x = s.x + 60.0;
    s.padding(ui, &["Padding"], "indicator-padding", bar_x, 23.0, &mut v.indicator_padding, tokens);
    s.ink += 164.0;
    let right = s.right();
    s.label(ui, s.x, "Active Color", Some(("indicator_active", VarType::Color)), "");
    s.label(ui, right, "Inactive Color", Some(("indicator_inactive", VarType::Color)), "");
    s.color(ui, s.x, Some("indicator_active"), "active", &mut v.active_color, theme, ColorRef::theme("Primary"), false);
    s.color(ui, right, Some("indicator_inactive"), "inactive", &mut v.inactive_color, theme, ColorRef::theme("Accent 1"), false);
    s.ink += 63.0;
    s.label(ui, s.x, "Dot Width", Some(("dot_width", VarType::Double)), "");
    s.label(ui, right, "Dot Height", Some(("dot_height", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("dot_width"), "dot-width", &mut v.dot_width);
    s.double(ui, right, HALF, Some("dot_height"), "dot-height", &mut v.dot_height);
    s.ink += 63.0;
    s.label(ui, s.x, "Expansion Factor", None, "");
    s.label(ui, right, "Spacing", Some(("dot_spacing", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("expansion_factor"), "expansion", &mut v.expansion_factor);
    s.double(ui, right, HALF, Some("dot_spacing"), "spacing", &mut v.spacing);
    s.ink += 63.0;
    s.label(ui, s.x, "Border Radius", Some(("dot_radius", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("dot_radius"), "radius", &mut v.radius);
    s.ink += 70.0;
    s.switch(ui, "Outline", None, "", &mut v.outline);
    s.finish(ui, 30.0);
}

/// « X ⚙ » with its field, « Y ⚙ » 63 under it with its, the reset on the X row's end and the 95 × 95 grid of 9 points
/// beside the fields (the chosen one an accent bar); X's ink on the strip's row. True when changed.
pub fn alignment(ui: &mut Ui, s: &mut Strip, point: &mut (f32, f32)) -> bool {
    let mut changed = false;
    let id = egui::Id::new(("strip-alignment", s.node));
    for (i, axis) in ["X", "Y"].into_iter().enumerate() {
        let ink = s.ink + 63.0 * i as f32;
        let r = crate::column_props::label_at(ui, s.x, ink, axis, crate::widgets::strip::MUTED);
        ui.painter().text(egui::pos2(r.right() + 9.0, ink + 5.0), egui::Align2::CENTER_CENTER, '\u{e986}', FontId::new(13.0, egui::FontFamily::Name("flutterflow-icons".into())), egui::Color32::from_rgb(0xF0, 0x9A, 0x6A));
        let field = egui::Rect::from_min_size(egui::pos2(s.x, ink + 19.0), vec2(169.0, 32.0));
        let value = if i == 0 { &mut point.0 } else { &mut point.1 };
        let mut v = *value;
        if crate::widgets::strip::double_field(ui, field, id.with(axis), &mut v) { *value = v.clamp(-1.0, 1.0); changed = true; }
    }
    if crate::widgets::strip::reset(ui, id.with("reset"), egui::pos2(s.x + s.w - 12.0, s.ink + 3.0), "Reset Alignment") { *point = (0.0, 0.0); changed = true; }
    let grid = egui::Rect::from_min_size(egui::pos2(s.x + s.w - 95.0, s.ink + 19.0), vec2(95.0, 95.0));
    ui.painter().rect_filled(grid, 8, egui::Color32::from_rgb(0x22, 0x27, 0x2C));
    for dy in -1i8..=1 {
        for dx in -1i8..=1 {
            let c = grid.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
            let hit = egui::Rect::from_center_size(c, vec2(26.0, 26.0));
            let response = ui.interact(hit, id.with(("point", dx, dy)), egui::Sense::click());
            let on = (point.0, point.1) == (dx as f32, dy as f32);
            if on {
                ui.painter().rect_filled(egui::Rect::from_center_size(c, vec2(12.0, 4.0)), 2, crate::app::ACCENT);
            } else if response.hovered() {
                ui.painter().rect_filled(hit.shrink(1.0), 5, crate::left::CARD_FILL);
                ui.painter().circle_filled(c, 2.0, TEXT);
            } else {
                ui.painter().circle_filled(c, 1.5, MUTED.gamma_multiply(0.6));
            }
            if response.clicked() { *point = (dx as f32, dy as f32); changed = true; }
        }
    }
    changed
}

/// `Container(width, height, child: Stack(children: [pages, dots]))` for a call written at `ind`: the PageView (in a
/// Padding for its margin) with its controller (`_pageControllers`, initialPage at most the last page), onPageChanged
/// (the On Page Swipe actions on its first line, else a rebuild with Update Page on Swipe), the axis, no swiping, and
/// its pages (each in a KeepAliveWidgetWrapper with Keep Page State Alive, shouldWrapInKeepAliveWidget 0x18d9e8); then
/// the dots: `Align(…, child: Padding(…, child:` a SmoothPageIndicator on the same controller, ExpandingDotsEffect
/// above an expansion factor of 1, else SlideEffect.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let v = p.page_view();
    let count = n.children.len().max(1);
    let controller = format!("_pageControllers['{}']", n.id);
    // Pages generated from a list (Generate Dynamic Children): the list, whose length is the dots' count.
    let generated = g.dynamic_items(n).map(|(list, _)| list);
    // Initial Page Index or its variable, at most the last page (as many as the list has when generated).
    let initial = match (crate::bindings::dart_value(g.project, p, "initial_page_index"), &generated) {
        (Some(i), None) => format!("({i}).toInt().clamp(0, {})", count - 1),
        (Some(i), Some(_)) => format!("({i}).toInt()"),
        (None, None) => (v.initial_index as usize).min(count - 1).to_string(),
        (None, Some(_)) => v.initial_index.to_string(),
    };
    let axis = if v.vertical { "Axis.vertical" } else { "Axis.horizontal" };
    let margin = v.margin != [0.0; 4];
    // The PageView is a child of the Stack (ind + 3), inside the margin's Padding when there is one.
    let pv = ind + if margin { 4 } else { 3 };
    let on_swipe = n.flows.iter().any(|f| f.trigger == Trigger::OnPageSwipe);
    let mut view = Call::new("PageView");
    if on_swipe {
        let body = g.callback_body(n, &[Trigger::OnPageSwipe], "value");
        view = view.inline(format!("onPageChanged: (value) async {{\n{body}}}"));
    }
    let pages = g.block(pv + 1, |g, at| {
        // One page a list item, the first child its template.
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
        // The dots' settings or their variables (the panel's ⚙).
        let effect = |expanding: bool| Call::new(if expanding { "smooth_page_indicator.ExpandingDotsEffect" } else { "smooth_page_indicator.SlideEffect" })
            .arg_if(expanding, "expansionFactor", || format!("{:.1}", g.number(p, "expansion_factor", v.expansion_factor)))
            .arg("spacing", format!("{:.1}", g.number(p, "dot_spacing", v.spacing)))
            .arg("radius", format!("{:.1}", g.number(p, "dot_radius", v.radius)))
            .arg("dotWidth", format!("{:.1}", g.number(p, "dot_width", v.dot_width)))
            .arg("dotHeight", format!("{:.1}", g.number(p, "dot_height", v.dot_height)))
            .arg("dotColor", g.bound_color(p, "indicator_inactive", &v.inactive_color))
            .arg("activeDotColor", g.bound_color(p, "indicator_active", &v.active_color))
            .arg("paintStyle", if v.outline { "PaintingStyle.stroke" } else { "PaintingStyle.fill" });
        // ExpandingDotsEffect above an expansion factor of 1, else SlideEffect: a variable chooses when the app runs.
        let bound_factor = crate::bindings::dart_value(g.project, p, "expansion_factor");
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
        // `Align(…, child: Padding(…, child:`, the dots one level in, `)),`.
        let padded = Call::new("Padding").inline(format!("padding: {}", edge(&v.indicator_padding))).child_inline(dots);
        children.push(Call::new("Align").inline(format!("alignment: AlignmentDirectional({:.1}, {:.1})", v.indicator_x, v.indicator_y)).child_open(padded));
    }
    let mut c = Call::new("Container");
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { c = c.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", h); }
    c.arg_call("child", Call::new("Stack").arg_list("children", children))
}

/// The page a PageView or a Carousel shows: the running page (the runtime's selection) in the preview, else the
/// editor's Active Page, else the Initial Page; at most the last.
pub fn shown_page(cx: &crate::layout::BuildCx, n: &Node, initial: usize, count: usize) -> usize {
    let active = if cx.preview() { None } else { n.props.spec.get("active_page").and_then(|v| v.parse::<usize>().ok()) };
    let running = if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.sel) } else { None };
    running.or(active).unwrap_or(initial).min(count.saturating_sub(1))
}

/// smooth_page_indicator 1.1.0: `calculateSize` of the dots (`SlideEffect`, or `ExpandingDotsEffect` above an
/// expansion factor of 1) in a `RotatedBox` when vertical, each dot a decorated box of a `Stack` (paint only).
fn indicator(cx: &mut crate::layout::BuildCx, n: &Node, count: usize, page: usize) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::tree::{Border, BorderSide, Decoration, Paint, Positioned};
    let v = n.props.page_view();
    let (w, h, gap) = (v.dot_width as f64, v.dot_height as f64, v.spacing as f64);
    let expanding = v.expansion_factor > 1.0;
    let factor = v.expansion_factor as f64;
    let along = if expanding { (w + gap) * (count as f64 - 1.0) + factor * w } else { w * count as f64 + gap * (count as f64 - 1.0) };
    // (start, length) of each dot along the indicator, the active one last (drawn over the others).
    let mut dots: Vec<(f64, f64, bool)> = Vec::new();
    if expanding {
        let mut at = 0.0;
        for i in 0..count {
            let len = if i == page { factor * w } else { w };
            dots.push((at, len, i == page));
            at += len + gap;
        }
    } else {
        dots.extend((0..count).map(|i| (i as f64 * (w + gap), w, false)));
        dots.push((page as f64 * (w + gap), w, true));
    }
    let (active, idle) = (cx.color(&v.active_color), cx.color(&v.inactive_color));
    let radius = v.radius as f64;
    let mut kids = Vec::new();
    for (start, len, on) in dots {
        let color = if on { active } else { idle };
        let d = Decoration {
            color: (!v.outline).then_some(color),
            border: v.outline.then(|| Border::all(1.0, color)).map(|mut b| { for s in [&mut b.left, &mut b.top, &mut b.right, &mut b.bottom] { *s = BorderSide { stroke_align: 0.0, ..*s }; } b }),
            border_radius: Some([radius.min(len / 2.0).min(h / 2.0); 4]),
            ..Default::default()
        };
        let dot = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "Dot");
        let pos = if v.vertical {
            Positioned { left: Some(0.0), top: Some(start), width: Some(h), height: Some(len), ..Default::default() }
        } else {
            Positioned { left: Some(start), top: Some(0.0), width: Some(len), height: Some(h), ..Default::default() }
        };
        kids.push(compose::positioned(&mut cx.tree, pos, dot));
    }
    let stack = compose::stack(&mut cx.tree, Default::default(), &kids);
    let (bw, bh) = if v.vertical { (h, along) } else { (along, h) };
    compose::sized_box(&mut cx.tree, Some(bw.max(0.0)), Some(bh.max(0.0)), Some(stack))
}

/// `code()` lowered (conception § 3.5, step 5): `Container(width:, height:)` › `Stack` › [`Padding(margin)`] ›
/// `PageView(scrollDirection:, children:)` (a `RenderViewport` around `SliverFillViewport`: each page tight to the
/// viewport, the shown page in view), then `Align(indicator alignment)` › `Padding(indicator padding)` › the dots.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::{Alignment, Axis, Edges};
    use crate::layout::prim::{ScrollOffset, SliverLayout, StackSpec, ViewportSpec};
    let p = &n.props;
    let v = p.page_view();
    let edges = |e: [f32; 4]| Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64);
    let pages: Vec<_> = if n.inspector.dynamic.is_some() { cx.children(n) } else { n.children.iter().map(|c| cx.child(c)).collect() };
    let count = pages.len();
    let page = shown_page(cx, n, v.initial_index as usize, count);
    let axis = if v.vertical { Axis::Vertical } else { Axis::Horizontal };
    let spec = ViewportSpec { axis, shrink_wrap: false, padding: Edges::ZERO, sliver: SliverLayout::Fill { fraction: 1.0, pad_ends: true }, offset: ScrollOffset::Page(page as f64) };
    let mut view = compose::viewport(&mut cx.tree, spec, &pages, "PageView");
    if v.margin != [0.0; 4] {
        view = compose::padding(&mut cx.tree, edges(v.margin), Some(view));
    }
    let mut children = vec![view];
    if v.show_indicator {
        let dots = indicator(cx, n, n.children.len().max(count), page);
        let padded = compose::padding(&mut cx.tree, edges(v.indicator_padding), Some(dots));
        children.push(compose::align(&mut cx.tree, Alignment::new(v.indicator_x as f64, v.indicator_y as f64), Some(padded)));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec::default(), &children);
    let width = cx.dimension(p, "width", p.width_mode, p.width);
    let height = cx.dimension(p, "height", p.height_mode, p.height);
    compose::container(&mut cx.tree, ContainerSpec { width, height, child: Some(stack), ..Default::default() })
}

pub fn unwritten(n: &crate::model::Node, setting: &str) -> Option<&'static str> {
    (!n.props.page_view().show_indicator && setting.starts_with("pageView.indicatorOptions.") && setting != "pageView.indicatorOptions.hasIndicator")
        .then_some("the page view has no indicator (hasIndicator off): its dots' settings aren't written")
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PageView).unwrap();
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
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the PageView and its Dart: axis, swiping, Keep Page State Alive, Update Page on Swipe,
    /// margin, initial page, the dots; wrong values are refused.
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 12.0, 16.0), child:", &format!("controller: _pageControllers['{id}'] ??= PageController(initialPage: 2),"),
            "onPageChanged: (_) => safeSetState(() {}),", "scrollDirection: Axis.vertical,", "physics: const NeverScrollableScrollPhysics(),", "KeepAliveWidgetWrapper(",
            "Align(alignment: AlignmentDirectional(-1.0, -1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(1.0, 2.0, 3.0, 4.0), child:", "axisDirection: Axis.vertical,",
            "effect: smooth_page_indicator.ExpandingDotsEffect(", "expansionFactor: 3.0,", "spacing: 4.5,", "radius: 2.0,", "dotWidth: 12.0,", "dotHeight: 6.0,",
            "dotColor: Color(0xFF123456),", "activeDotColor: context.appColors.secondary,", "paintStyle: PaintingStyle.stroke,"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        // The agent reads back what it wrote; the stored settings aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["scrollDirection"], &view["props"]["indicatorAlignment"], &view["props"]["activePage"]), (&json!("vertical"), &json!("topStart"), &json!(1)));
        assert!(!view["props"].as_object().unwrap().contains_key("page_view") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        // A point off the grid, no indicator, no margin.
        set(&mut p, id, json!({ "indicatorAlignment": { "x": 0.5, "y": 1 }, "showIndicator": false, "margin": [0, 0, 0, 0], "activePage": null })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.page_view().indicator_x, n.props.spec.get("active_page")), (0.5, None));
        let view = crate::ai_builder::compact_node(n);
        assert_eq!(view["props"]["indicatorAlignment"], json!({ "x": 0.5, "y": 1.0 }));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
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

    /// The panel's ⚙ are exported: Initial Page Index (at most the last page), the dots' colours, sizes, spacing,
    /// radius and Expansion Factor (choosing the effect when the app runs).
    #[test]
    fn the_panel_variables_are_exported() {
        let mut p = Project::blank("Pages");
        for (name, ty, value) in [("count", crate::model::VarType::Integer, "1"), ("value", crate::model::VarType::Double, "4"), ("tint", crate::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::model::Variable::new(name, ty, value));
        }
        let mut view = Node::new(Kind::PageView);
        for (key, name, ty) in [("initial_page_index", "count", "Integer"), ("indicator_inactive", "tint", "Color"), ("indicator_active", "tint", "Color"), ("dot_width", "value", "Double"),
            ("dot_height", "count", "Integer"), ("dot_spacing", "value", "Double"), ("expansion_factor", "value", "Double"), ("dot_radius", "value", "Double")] {
            bind(&mut view, key, name, ty);
        }
        let id = view.id;
        p.pages[0].root.children.push(view);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let effect = "smooth_page_indicator.ExpandingDotsEffect(expansionFactor: (value).toDouble(), spacing: (value).toDouble(), radius: (value).toDouble(), dotWidth: (value).toDouble(), dotHeight: (appCount).toDouble(), dotColor: tint, activeDotColor: tint, paintStyle: PaintingStyle.fill)";
        for line in [format!("controller: _pageControllers['{id}'] ??= PageController(initialPage: (appCount).toInt().clamp(0, 2)),"),
            format!("effect: (value) > 1 ? {effect} : smooth_page_indicator.SlideEffect(")] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
    }

    /// Control Page View and Control Carousel move the widget's controller: next, previous, to an index.
    #[test]
    fn control_page_view_and_carousel_move_their_controllers() {
        let mut p = Project::blank("Pages");
        let view = Node::new(Kind::PageView);
        let carousel = Node::new(Kind::Carousel);
        let (view_id, carousel_id) = (view.id, carousel.id);
        let control = |kind: &str, widget: u64, action: &str| {
            let mut call = crate::actions::new_call(crate::actions::def(kind).unwrap());
            call.params.insert("widget".into(), widget.to_string());
            call.params.insert("action".into(), action.into());
            call.params.insert("index".into(), "2".into());
            crate::model::Action::Do(call)
        };
        let mut button = Node::new(Kind::Button).on_tap(control("page_view", view_id, "Next"));
        button.flows[0].actions.push(control("page_view", view_id, "Jump To"));
        button.flows[0].actions.push(control("carousel", carousel_id, "Previous"));
        p.pages[0].root.children = vec![view, carousel, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in [format!("await _pageControllers['{view_id}']?.nextPage(duration: Duration(milliseconds: 300), curve: Curves.ease);"),
            format!("await _pageControllers['{view_id}']?.animateToPage(2, duration: Duration(milliseconds: 500), curve: Curves.ease);"),
            format!("await _carouselControllers['{carousel_id}']?.previousPage(duration: Duration(milliseconds: 300), curve: Curves.ease);")] {
            assert!(code.contains(&line), "{line}\n{code}");
        }
        assert!(!code.contains("needs its online service"), "{code}");
    }

    /// Generated pages: one page a list item (the first child the template), the dots counting the items.
    #[test]
    fn generated_pages_are_one_a_list_item() {
        let mut p = Project::blank("Pages");
        let mut items = crate::model::Variable::new("items", crate::model::VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        let mut view = Node::new(Kind::PageView);
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
        value.ty = Some(crate::model::VarType::String);
        view.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        let id = view.id;
        p.pages[0].root.children.push(view);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("final items{id} = ")) && code.contains(&format!("return List<Widget>.generate(items{id}.length, (itemIndex) {{")), "{code}");
        assert!(code.contains("count: (((items) as List? ?? const [])).length,"), "{code}");
    }
}
