pub(crate) use crate::widget::expandable::*;
use crate::core::model::{ColorRef, Kind, Node, VarType, WidgetProps};
use crate::editor::tone::ff;
use egui::{Rect, Ui};
use super::panel::{Editor, PanelCtx, Row, Section};
use super::strip::{HALF, Strip};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Expandable, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [Section; 2] = [
    Section::Titled("Style Properties", "width height background color header alignment", &[Row::Editor(Editor::Custom(style))]),
    Section::Titled("Icon Properties", "icon collapsed expanded size color padding", &[Row::Editor(Editor::Custom(icons))]),
];
fn spec_switch(ui: &mut Ui, s: &mut Strip, p: &mut WidgetProps, kind: Kind, key: &'static str, label: &str, bound: bool) {
    let mut on = crate::editor::property::widget_specs::on(p, kind, key);
    if s.switch(ui, &ff(label), bound.then_some((key, VarType::Boolean)), "", &mut on) { p.spec.insert(key.into(), on.to_string()); }
}
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = ctx.kind;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 8.0);
    s.label(ui, s.x, &ff("Active View"), None, "");
    let expanded = crate::editor::property::widget_specs::text(p, k, "view") == "Expanded";
    if let Some(i) = s.select(ui, "view", &[ff("Collapsed").as_str(), ff("Expanded").as_str()], usize::from(expanded)) { p.spec.insert("view".into(), VIEWS[i].0.into()); }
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
fn style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, theme) = (ctx.kind, ctx.theme);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.size_pair(ui, p, true);
    s.ink += 64.0;
    s.label(ui, s.x, &ff("Background Color"), Some(("background", VarType::Color)), "");
    let mut c = crate::editor::property::widget_specs::color(p, k, "background");
    if s.color(ui, s.x, Some("background"), "background", &mut c, theme, ColorRef::None, true) { p.spec.insert("background".into(), crate::editor::property::widget_specs::encode_color(&c)); }
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Header Alignment"), None, "");
    let at = ALIGNS.iter().position(|(l, _)| *l == crate::editor::property::widget_specs::text(p, k, "header_align")).unwrap_or(0);
    let names: Vec<String> = ALIGNS.iter().map(|(l, _)| ff(l)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    if let Some(i) = s.select(ui, "header-align", &names, at) { p.spec.insert("header_align".into(), ALIGNS[i].0.into()); }
    s.finish(ui, 60.0);
}
fn icons(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, theme, custom, tokens) = (ctx.kind, ctx.theme, ctx.custom_icons, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    spec_switch(ui, &mut s, p, k, "has_icon", "Has Icon", false);
    if !crate::editor::property::widget_specs::on(p, k, "has_icon") { s.finish(ui, 30.0); return; }
    for (label, key) in [("Collapsed Icon", "collapsed_icon"), ("Expanded Icon", "expanded_icon")] {
        s.ink += if key == "collapsed_icon" { 33.0 } else { 63.0 };
        s.label(ui, s.x, &ff(label), None, "");
        let rect = Rect::from_min_size(egui::pos2(s.x, s.ink + 18.0), egui::vec2(HALF, 32.0));
        let mut value = crate::editor::property::widget_specs::text(p, k, key);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
        if crate::editor::property::icon_picker::button_clearable(&mut child, ("expandable-icon", s.node, key), &mut value, custom) { p.spec.insert(key.into(), value); }
    }
    s.ink += 63.0;
    let right = s.right();
    s.label(ui, s.x, &ff("Icon Size"), Some(("icon_size", VarType::Double)), "");
    s.label(ui, right, &ff("Icon Color"), Some(("icon_color", VarType::Color)), "");
    let mut size = crate::editor::property::widget_specs::opt(p, k, "icon_size");
    if s.optional(ui, s.x, HALF, Some("icon_size"), "icon-size", "", &mut size) {
        match size { Some(v) => { p.spec.insert("icon_size".into(), v.to_string()); } None => { p.spec.remove("icon_size"); } }
    }
    let mut c = crate::editor::property::widget_specs::color(p, k, "icon_color");
    if s.color(ui, right, Some("icon_color"), "icon-color", &mut c, theme, ColorRef::None, true) { p.spec.insert("icon_color".into(), crate::editor::property::widget_specs::encode_color(&c)); }
    s.ink += 63.0;
    let mut pad = crate::editor::property::widget_specs::pad(p, k, "icon_padding");
    let before = pad;
    let bar_x = s.x + 70.0;
    let bottom = s.padding(ui, &[ff("Icon").as_str(), ff("Padding").as_str()], "icon-padding", bar_x, 38.0, &mut pad, tokens);
    if pad != before { p.spec.insert("icon_padding".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    s.ink = bottom;
    s.finish(ui, 9.0);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Axis, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisSize, StackSpec};
    use crate::render::layout::tree::{Paint, Positioned};
    use crate::render::layout::{compose, reserved};
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let slotted = slots(n);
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
    let open = if cx.preview() {
        cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or_else(|| ws::on(p, k, "initial"))
    } else {
        ws::text(p, k, "view") == "Expanded"
    };
    if ws::on(p, k, "has_icon") && (cx.preview() || !open) {
        let size = ws::opt(p, k, "icon_size").unwrap_or(24.0) as f64;
        let key = if open { "expanded_icon" } else { "collapsed_icon" };
        let name = Some(ws::text(p, k, key)).filter(|v| !v.trim().is_empty()).unwrap_or_else(|| if open { "expand_less".into() } else { "expand_more".into() });
        let color = match ws::color(p, k, "icon_color") { crate::core::model::ColorRef::None => 0x8A00_0000, c => cx.color(&c) };
        let icon = crate::widget::ui::icon::icon_box(cx, &name, size, color);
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
    cx.part(n.id, row);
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
    let color = crate::editor::property::widget_specs::color(p, k, "background");
    let color = (color != crate::core::model::ColorRef::None).then(|| cx.color(&color));
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, color, child: Some(panel), ..Default::default() })
}
