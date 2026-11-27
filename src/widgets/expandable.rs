//! Expandable in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! An Expandable is exported as the original does (round19/code/Expandable.dart): a Container of its width, height
//! and background holding the expandable package's ExpandableNotifier, its ExpandableController kept in the page
//! state (`_expandableControllers`, crate::variable_sources, Initially Expanded its initialExpanded), around an
//! ExpandablePanel: its header's text as the header (in Title Medium), an empty collapsed view, its children as the
//! expanded view (a Column), and ExpandableThemeData with Tap Header to Toggle, Tap Body to Expand / Collapse, the
//! header alignment, Has Icon, the Collapsed / Expanded Icon, Icon Size and Icon Color, each maybe its variable. Its
//! header's text is `text` (an imported Expandable takes the text of its header; its expanded view, else its collapsed
//! one, becomes its children: ff_import). The Toggle Expandable action (actions.rs) toggles the controller. Its rows
//! are spec rows (`ROWS`, drawn by right::spec_ui); Active View is the editor's only (the canvas shows that view).
//! Additional Flutter Properties go into the ExpandablePanel.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::strip::{Strip, HALF};
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{icon, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType, WidgetProps};
use crate::widget_specs::{h, head, r, F, R};
use egui::{Rect, Ui};
use serde_json::json;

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
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("widget-tree-icons", '\u{e800}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Tap Body to Expand", "Initially Expanded", "Has Icon"],
    plain_half: &[],
    plain_icon_titles: true,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // 15-expandable/03: Width inf, Height 200 (its header and views are its slots, WidgetSpec::children;
    // `text` is an older Expandable's header).
    *p.text_mut() = "Expandable header".into();
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // 15-expandable/01-ajout: « Header » (a Text « Header »), « Collapsed View » and « Expanded View » (each a
    // Column holding a Text « Collapsed body text » / « Expanded body text »).
    let slot = |name: &str, child: Node| { let mut s = Node::new(Kind::PlaceholderWidget).kids(vec![child]); s.name = name.into(); s };
    let body = |t: &str| Node::new(Kind::Column).kids(vec![super::sample_text(t, "Label Medium")]);
    vec![
        slot(super::expandable::HEADER, super::sample_text("Header", "Title Large")),
        slot(super::expandable::COLLAPSED, body("Collapsed body text")),
        slot(super::expandable::EXPANDED, body("Expanded body text")),
    ]
}

/// Its rows (15-expandable): their defaults and their keys (the panel draws them, `properties`, `style`, `icons`).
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

const VIEWS: &[(&str, &str)] = &[("Collapsed", "collapsed"), ("Expanded", "expanded")];
const ALIGNS: &[(&str, &str)] = &[("Center", "center"), ("Start", "start"), ("End", "end")];

// `title` is ExpansionTile's: the header's text, kept in the stored `text`.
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

/// The Expandable Properties section (its head without a chevron), then Style Properties and Icon Properties
/// (15-expandable/02…12).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [Section; 2] = [
    Section::Titled("Style Properties", "width height background color header alignment", &[Row::Editor(Editor::Custom(style))]),
    Section::Titled("Icon Properties", "icon collapsed expanded size color padding", &[Row::Editor(Editor::Custom(icons))]),
];

/// A spec switch on the strip's row (its key, its label, its ⚙).
fn spec_switch(ui: &mut Ui, s: &mut Strip, p: &mut WidgetProps, kind: Kind, key: &'static str, label: &str, bound: bool) {
    let mut on = crate::widget_specs::on(p, kind, key);
    if s.switch(ui, label, bound.then_some((key, VarType::Boolean)), "", &mut on) { p.spec.insert(key.into(), on.to_string()); }
}

/// Active View (Collapsed, Expanded: the view the canvas shows), Initially Expanded, Tap Header to Toggle ⚙, Tap Body
/// to Expand ⚙, Tap Body to Collapse ⚙ (the inks 31, 72 and 42 apart).
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 8.0);
    s.label(ui, s.x, "Active View", None, "");
    let expanded = crate::widget_specs::text(p, k, "view") == "Expanded";
    if let Some(i) = s.select(ui, "view", &["Collapsed", "Expanded"], usize::from(expanded)) { p.spec.insert("view".into(), VIEWS[i].0.into()); }
    s.ink += 72.0;
    spec_switch(ui, &mut s, p, k, "initial", "Initially Expanded", false);
    s.ink += 42.0;
    spec_switch(ui, &mut s, p, k, "tap_header", "Tap Header to Toggle", true);
    s.ink += 42.0;
    spec_switch(ui, &mut s, p, k, "tap_expand", "Tap Body to Expand", true);
    s.ink += 42.0;
    spec_switch(ui, &mut s, p, k, "tap_collapse", "Tap Body to Collapse", true);
    s.finish(ui, 30.0);
}

/// Width | Height ⚙, Background Color ⚙, Header Alignment (Center, Start, End).
fn style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, theme) = (ctx.kind, ctx.theme);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.size_pair(ui, p, true);
    s.ink += 64.0;
    s.label(ui, s.x, "Background Color", Some(("background", VarType::Color)), "");
    let mut c = crate::widget_specs::color(p, k, "background");
    if s.color(ui, s.x, Some("background"), "background", &mut c, theme, ColorRef::None, true) { p.spec.insert("background".into(), crate::widget_specs::encode_color(&c)); }
    s.ink += 63.0;
    s.label(ui, s.x, "Header Alignment", None, "");
    let at = ALIGNS.iter().position(|(l, _)| *l == crate::widget_specs::text(p, k, "header_align")).unwrap_or(0);
    let names: Vec<&str> = ALIGNS.iter().map(|(l, _)| *l).collect();
    if let Some(i) = s.select(ui, "header-align", &names, at) { p.spec.insert("header_align".into(), ALIGNS[i].0.into()); }
    s.finish(ui, 60.0);
}

/// Has Icon and, while on, Collapsed Icon and Expanded Icon (« None » until chosen), Icon Size ⚙ | Icon Color ⚙ and Icon
/// Padding (15-expandable/03…06).
fn icons(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, theme, custom, tokens) = (ctx.kind, ctx.theme, ctx.custom_icons, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    spec_switch(ui, &mut s, p, k, "has_icon", "Has Icon", false);
    if !crate::widget_specs::on(p, k, "has_icon") { s.finish(ui, 30.0); return; }
    for (label, key) in [("Collapsed Icon", "collapsed_icon"), ("Expanded Icon", "expanded_icon")] {
        s.ink += if key == "collapsed_icon" { 33.0 } else { 63.0 };
        s.label(ui, s.x, label, None, "");
        let rect = Rect::from_min_size(egui::pos2(s.x, s.ink + 18.0), egui::vec2(HALF, 32.0));
        let mut value = crate::widget_specs::text(p, k, key);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
        if crate::icon_picker::button_clearable(&mut child, ("expandable-icon", s.node, key), &mut value, custom) { p.spec.insert(key.into(), value); }
    }
    s.ink += 63.0;
    let right = s.right();
    s.label(ui, s.x, "Icon Size", Some(("icon_size", VarType::Double)), "");
    s.label(ui, right, "Icon Color", Some(("icon_color", VarType::Color)), "");
    let mut size = crate::widget_specs::opt(p, k, "icon_size");
    if s.optional(ui, s.x, HALF, Some("icon_size"), "icon-size", "", &mut size) {
        match size { Some(v) => { p.spec.insert("icon_size".into(), v.to_string()); } None => { p.spec.remove("icon_size"); } }
    }
    let mut c = crate::widget_specs::color(p, k, "icon_color");
    if s.color(ui, right, Some("icon_color"), "icon-color", &mut c, theme, ColorRef::None, true) { p.spec.insert("icon_color".into(), crate::widget_specs::encode_color(&c)); }
    s.ink += 63.0;
    let mut pad = crate::widget_specs::pad(p, k, "icon_padding");
    let before = pad;
    let bar_x = s.x + 70.0;
    let bottom = s.padding(ui, &["Icon", "Padding"], "icon-padding", bar_x, 38.0, &mut pad, tokens);
    if pad != before { p.spec.insert("icon_padding".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    s.ink = bottom;
    s.finish(ui, 9.0);
}

/// The names of a new Expandable's slots (15-expandable/01-ajout): its header, its collapsed and expanded views, each
/// a PlaceholderWidget holding its widget.
pub const HEADER: &str = "Header";
pub const COLLAPSED: &str = "Collapsed View";
pub const EXPANDED: &str = "Expanded View";

/// The header, collapsed and expanded slots of an Expandable made of them (a new one: three PlaceholderWidgets); an
/// older one has its header's text (`text`) and its children as the expanded view.
pub fn slots(n: &Node) -> Option<[&Node; 3]> {
    match n.children.as_slice() {
        [h, c, e] if [h, c, e].iter().all(|s| s.kind == Kind::PlaceholderWidget) => Some([h, c, e]),
        _ => None,
    }
}

/// The page state's map of the Expandables' controllers (Toggle Expandable reaches one by the widget's id).
pub fn controller(id: impl std::fmt::Display) -> String {
    format!("_expandableControllers['{id}']")
}

/// The header's text settings: Title Medium as a new Expandable's, else an import's (spec "header_style", "header_size",
/// "header_bold", "header_color", "weight_regular": VocoStar SettingsSupport's 16 regular grey questions in Display
/// Small); its padding (spec "header_padding").
fn header(p: &WidgetProps) -> (WidgetProps, [f32; 4]) {
    let spec = |k: &str| p.spec.get(k).map(|v| v.trim()).filter(|v| !v.is_empty());
    let mut h = WidgetProps::default();
    *h.style_mut() = spec("header_style").unwrap_or("Title Medium").into();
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
    // An icon left at None (15-expandable/05) keeps the package's (expand_more, expand_less): not written.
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
            // ExpandableThemeData.iconPadding is an EdgeInsets (not directional).
            let e = ws::pad(p, k, "icon_padding");
            if e.iter().all(|v| *v == e[0]) { format!("EdgeInsets.all({:.1})", e[0]) } else { format!("EdgeInsets.fromLTRB({:.1}, {:.1}, {:.1}, {:.1})", e[0], e[1], e[2], e[3]) }
        });
    let (w, h, color) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height), g.spec_color(p, k, "background"));
    let boxed = w.is_some() || h.is_some() || color.is_some();
    // The Container at `ind` (when it has a size or a colour), the notifier under it, the panel under the notifier, its
    // arguments one further.
    let at = ind + if boxed { 3 } else { 2 };
    let panel = if let Some([header, collapsed, expanded]) = slots(n) {
        // A new Expandable: each slot's widget (or Container()).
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
            let text = format!("Text({}, style: {})", g.bound_text(p, "text", p.text()), crate::widgets::text::text_style(g, &text_node));
            if pad == [0.0; 4] { text } else { format!("Padding(padding: {}, child: {text})", crate::codegen::edge(&pad)) }
        })
        .arg("collapsed", "Container()")
        .arg_call("expanded", expanded)
    };
    let panel = panel.arg_call("theme", theme);
    let notifier = Call::new("ExpandableNotifier")
        .arg("controller", format!("{} ??= ExpandableController(initialExpanded: {})", controller(n.id), g.spec_on(p, k, "initial")))
        .arg_call("child", panel);
    // A Container with nothing but its child builds only its child (`avoid_unnecessary_containers`).
    if !boxed { return notifier; }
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
    let slotted = slots(n);
    // The header: its slot's widget, or (an older Expandable) the panel's text in Title Medium, as `Text(…, style:
    // titleMedium)` writes it.
    let header = match slotted {
        Some([h, _, _]) => cx.child(h),
        None => {
            let (header_props, pad) = header(p);
            let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
            let header = reserved::text(cx, &header_props, text);
            if pad == [0.0; 4] { header } else {
                compose::padding(&mut cx.tree, Edges::ltrb(pad[0] as f64, pad[1] as f64, pad[2] as f64, pad[3] as f64), Some(header))
            }
        }
    };
    let mut row = vec![compose::expanded(&mut cx.tree, 1, header)];
    // Open or not: the header's icon shows it, and the body below. In the preview the running state (from Initially
    // Expanded); in the editor the Active View (15-expandable/12-vue-expanded).
    let open = if cx.preview() {
        cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or_else(|| ws::on(p, k, "initial"))
    } else {
        ws::text(p, k, "view") == "Expanded"
    };
    // The editor shows the Expanded view without the header's icon (15-expandable/12-vue-expanded).
    if ws::on(p, k, "has_icon") && (cx.preview() || !open) {
        let size = ws::opt(p, k, "icon_size").unwrap_or(24.0) as f64;
        // `ExpandableIcon`: the Collapsed (else Expanded) Icon, in Icon Color, else the theme's black54. Its box was
        // laid out, its glyph not drawn: the canvas showed no chevron where Flutter and FlutterFlow do (T6
        // expandable, VocoStar SettingsSupport).
        let key = if open { "expanded_icon" } else { "collapsed_icon" };
        let name = Some(ws::text(p, k, key)).filter(|v| !v.trim().is_empty()).unwrap_or_else(|| if open { "expand_less".into() } else { "expand_more".into() });
        let color = match ws::color(p, k, "icon_color") { crate::model::ColorRef::None => 0x8A00_0000, c => cx.color(&c) };
        let icon = crate::widgets::icon::icon_box(cx, &name, size, color);
        let ip = ws::pad(p, k, "icon_padding");
        let edges = if ip == [0.0; 4] { Edges::all(8.0) } else { Edges::ltrb(ip[0] as f64, ip[1] as f64, ip[2] as f64, ip[3] as f64) };
        row.push(compose::padding(&mut cx.tree, edges, Some(icon)));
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
    let (collapsed, expanded) = match slotted {
        Some([_, c, e]) => (cx.child(c), cx.child(e)),
        None => {
            let collapsed = compose::container(&mut cx.tree, compose::ContainerSpec::default());
            let kids = cx.children(n);
            let column = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
            (collapsed, compose::flex(&mut cx.tree, column, &kids))
        }
    };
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
        let controller = format!("controller: _expandableControllers['{id}'] ??= ExpandableController(initialExpanded: true),");
        for line in ["color: context.appColors.primary,\n", "child: ExpandableNotifier(", &controller, "child: ExpandablePanel(",
            "header: Text('More', style: context.appTextStyles.titleMedium),", "collapsed: Container(),", "expanded: Column(", "mainAxisSize: MainAxisSize.min,",
            "children: <Widget>[", "Text('Hello World',", "theme: ExpandableThemeData(", "tapHeaderToExpand: false,", "tapBodyToExpand: true,", "tapBodyToCollapse: true,",
            "headerAlignment: ExpandablePanelHeaderAlignment.top,", "hasIcon: false,", "expandIcon: Icons.add,", "collapseIcon: Icons.remove,", "iconSize: 20.0,", "iconColor: Color(0xFFE53935),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        assert!(code.contains("final Map<String, ExpandableController> _expandableControllers = {};") && crate::codegen::pubspec(&p).text.contains("expandable: 5.0.1"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["expandedAlignment"], &view["props"]["iconColor"], &view["props"]["iconSize"]),
            (&json!("More"), &json!("start"), &json!("#E53935"), &json!(20)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("text"), "{view}");
        // Null gives a row back its default.
        set(&mut p, id, json!({ "expandedAlignment": null, "backgroundColor": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("headerAlignment: ExpandablePanelHeaderAlignment.center,") && !code.contains("color: context.appColors.primary,\n"), "{code}");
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
        for line in ["width: 240.0,", "ExpandableController(initialExpanded: flag),", "tapBodyToExpand: flag,", "hasIcon: flag,",
            "expandIcon: glyph,", "iconSize: (value).toDouble(),", "controller: null,",
            &format!("_expandableControllers['{id}']?.toggle();")] {
            assert!(code.contains(line), "{line}\n{code}");
        }
    }
}
