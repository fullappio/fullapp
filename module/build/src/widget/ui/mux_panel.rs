pub(crate) use crate::widget::mux_panel::*;
use crate::core::model::{Node, VarType};
use crate::editor::property::widget_specs as ws;
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};

pub static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(broadcast))];
static START_STYLE: [Row; 1] = [Row::Editor(Editor::Custom(start_style))];
static START_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(start_text))];
static START_ICON: [Row; 2] = [Row::TitleBinding("Start Button Icon", "start_icon", VarType::String), Row::Editor(Editor::Custom(start_icon))];
static STOP: [Row; 1] = [Row::Editor(Editor::Custom(stop))];
static FLIP: [Row; 1] = [Row::Editor(Editor::Custom(flip))];
static LIVE_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(live_text))];
static LIVE_BOX: [Row; 1] = [Row::Editor(Editor::Custom(live_box))];
static DURATION_TEXT: [Row; 1] = [Row::Editor(Editor::Custom(duration_text))];
static DURATION_BOX: [Row; 1] = [Row::Editor(Editor::Custom(duration_box))];
pub static SECTIONS: [Section; 9] = [
    Section::Titled("Start Button Style", "start button width height fill color elevation border radius", &START_STYLE),
    Section::Titled("Start Button Text", "folded start button text font size color weight", &START_TEXT),
    Section::Titled("Start Button Icon", "start button icon size color", &START_ICON),
    Section::Titled("Stop Button", "folded stop button icon size color background", &STOP),
    Section::Titled("Flip Camera Button", "folded flip camera button icon size color background", &FLIP),
    Section::Titled("Live Text Style", "folded live text style font size color weight", &LIVE_TEXT),
    Section::Titled("Live Container & Icon", "folded live container icon background color", &LIVE_BOX),
    Section::Titled("Duration Text Style", "folded duration text style font size color weight", &DURATION_TEXT),
    Section::Titled("Duration Container", "folded duration container background color", &DURATION_BOX),
];
fn broadcast(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    fine::body(ui, |ui, lay| {
        fine::spec_rows(ui, lay, ctx, &rows(&["show_streaming", "latency", "audio"]));
        fine::size_pair(ui, lay, ctx, true);
        let value = ws::opt(ctx.props, K, "radius");
        let right = lay.x + lay.w;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "radius", value, right) { set_number(ctx, "radius", v); }
        lay.space(2.0);
    });
}
fn set_number(ctx: &mut PanelCtx, key: &str, v: Option<f32>) {
    match v { Some(v) => { ctx.props.spec.insert(key.into(), v.to_string()); } None => { ctx.props.spec.insert(key.into(), String::new()); } }
}
fn start_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    fine::body(ui, |ui, lay| {
        for (col, (text, key)) in [("Width", "start_w"), ("Height", "start_h")].into_iter().enumerate() {
            let raw = ws::raw(ctx.props, K, key);
            let mut value = if raw.trim() == "inf" { Some(f32::INFINITY) } else { raw.trim().parse::<f32>().ok() };
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            let var = Some((key, VarType::Double));
            if fine::size_cell(ui, ctx, lay.col(col), HALF, lay.y, &ff(text), var, &mut value, &mut percent, true) {
                ctx.props.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
                if percent { ctx.props.spec.insert(unit_key, "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
        }
        lay.next(ROW + 1.0);
        fine::spec_rows(ui, lay, ctx, &rows(&["start_fill", "start_elevation", "start_border", "start_border_w"]));
        lay.y -= 1.0;
        let value = ws::opt(ctx.props, K, "start_radius");
        let right = lay.x + lay.w - 12.0;
        if let Some(v) = fine::radius_row(ui, lay, ctx, "start_radius", value, right) { set_number(ctx, "start_radius", v); }
        lay.space(9.0);
    });
}
fn start_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["start_text", "start_text_size", "start_text_color", "start_text_weight"])));
}
fn icon_rows(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str, more: &[&str]) {
    use super::fine;
    let top = lay.y - 1.0;
    let bound = crate::editor::property::text_panel::bound_chip(ui, egui::Rect::from_min_size(egui::pos2(lay.x, top), egui::vec2(fine::HALF, fine::FIELD)), (ctx.id, key), ctx.bindings, key);
    if !bound {
        if let Some(v) = fine::icon_chip(ui, ctx, lay.x, top, key, &ws::text(ctx.props, K, key)) { ctx.props.spec.insert(key.into(), v); }
    }
    lay.y = top + fine::FIELD + fine::AFTER - 1.0;
    lay.first = false;
    fine::spec_rows(ui, lay, ctx, &rows(more));
}
fn start_icon(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| icon_rows(ui, lay, ctx, "start_icon", &["start_icon_size", "start_icon_color"]));
}
fn icon_head(ui: &mut Ui, lay: &mut super::fine::Lay, ctx: &mut PanelCtx, key: &'static str) -> bool {
    use egui::{pos2, vec2, Align2, Id, Rect, Sense};
    let id = Id::new(("mux-icon-head", ctx.id, key));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(true);
    let top = lay.y + 6.0;
    let l = super::fine::label(ui, ctx, lay.x, top, &ff("Icon"), Some((key, VarType::String)));
    let chevron = pos2(lay.x + lay.w - 7.0, l.center().y);
    ui.painter().text(chevron, Align2::CENTER_CENTER, if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT }.to_string(), fullapp_ui::control::lucide(13.0), fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted));
    if ui.interact(Rect::from_center_size(chevron, vec2(24.0, 24.0)), id, Sense::click()).clicked() { open = !open; ui.data_mut(|d| d.insert_temp(open_id, open)); }
    lay.y = top + 30.0;
    lay.first = false;
    open
}
fn stop(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        if icon_head(ui, lay, ctx, "stop_icon") { icon_rows(ui, lay, ctx, "stop_icon", &["stop_icon_size", "stop_icon_color"]); }
        super::fine::spec_rows(ui, lay, ctx, &rows(&["stop_bg"]));
    });
}
fn flip(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        if icon_head(ui, lay, ctx, "flip_icon") { icon_rows(ui, lay, ctx, "flip_icon", &["flip_icon_size", "flip_icon_color"]); }
        super::fine::spec_rows(ui, lay, ctx, &rows(&["flip_bg"]));
    });
}
fn live_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["live_text_size", "live_text_color", "live_text_weight"])));
}
fn live_box(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["live_bg", "live_icon_color"])));
}
fn duration_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["duration_text_size", "duration_text_color", "duration_text_weight"])));
}
fn duration_box(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| super::fine::spec_rows(ui, lay, ctx, &rows(&["duration_bg"])));
}
fn streaming(cx: &crate::render::layout::BuildCx, n: &Node) -> bool {
    if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.on).unwrap_or(false) } else { ws::on(&n.props, K, "show_streaming") }
}
fn argb(cx: &crate::render::layout::BuildCx, p: &crate::core::model::WidgetProps, key: &str) -> u32 {
    cx.color(&ws::color(p, K, key))
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Axis, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize, StackFit, StackSpec};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::{Border, BoxShadow, BoxShape, Decoration, Paint, Positioned};
    use crate::render::layout::{compose, reserved, style};
    let p = &n.props;
    let camera = if cx.preview() {
        let mut bands = vec![];
        for (top, bottom, share) in CAMERA {
            let fill = compose::sized_box_expand(&mut cx.tree, None);
            let band = compose::decorated_box(&mut cx.tree, Decoration { gradient: Some(vec![top, bottom]), ..Decoration::default() }, Some(fill));
            bands.push(compose::expanded(&mut cx.tree, (share * 100.0) as u32, band));
        }
        compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &bands)
    } else {
        let photo = compose::leaf(&mut cx.tree, crate::render::layout::prim::LeafRule::Biggest);
        cx.special.insert(photo, crate::render::layout::build::Special::Image { source: crate::render::media::MUX_CAMERA.into(), fit: crate::core::model::ImageFit::Cover, radius: 0.0 });
        photo
    };
    let mut layers = vec![compose::positioned(&mut cx.tree, Positioned::FILL, camera)];
    let weight_of = |key: &str| weight(p, key);
    let text = |cx: &mut crate::render::layout::BuildCx, s: String, prefix: &str| {
        let span = style::material_span(s, style::BODY_MEDIUM, Some(num(p, &format!("{prefix}_size"))), weight_of(&format!("{prefix}_weight")), Some(argb(cx, p, &format!("{prefix}_color"))));
        reserved::span_text(cx, span, TextAlign::Start, Some(1))
    };
    let round = |cx: &mut crate::render::layout::BuildCx, size: f64, color: u32, child: crate::render::layout::BoxId| {
        let c = compose::center(&mut cx.tree, Some(child));
        compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(size), height: Some(size), decoration: Some(Decoration { color: Some(color), shape: BoxShape::Circle, ..Decoration::default() }), child: Some(c), ..Default::default() })
    };
    let icon = |cx: &mut crate::render::layout::BuildCx, key: &str| {
        let name = ws::text(p, K, &format!("{key}_icon"));
        let size = num(p, &format!("{key}_icon_size"));
        let color = argb(cx, p, &format!("{key}_icon_color"));
        (!name.is_empty()).then(|| super::icon::icon_box(cx, &name, size, color))
    };
    if streaming(cx, n) {
        let dot_color = argb(cx, p, "live_icon_color");
        let dot = compose::container(&mut cx.tree, compose::ContainerSpec { width: Some(10.0), height: Some(10.0), decoration: Some(Decoration { color: Some(dot_color), shape: BoxShape::Circle, ..Decoration::default() }), ..Default::default() });
        let gap = compose::sized_box(&mut cx.tree, Some(8.0), None, None);
        let live_default = "Live";
        let live = text(cx, live_default.into(), "live_text");
        let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &[dot, gap, live]);
        let tag = |cx: &mut crate::render::layout::BuildCx, key: &str, child| { let fill = argb(cx, p, key); compose::container(&mut cx.tree, compose::ContainerSpec { padding: Some(Edges::symmetric(16.0, 8.0)), decoration: Some(Decoration { color: Some(fill), border_radius: Some([8.0; 4]), ..Decoration::default() }), child: Some(child), ..Default::default() }) };
        let live = tag(cx, "live_bg", row);
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(16.0), top: Some(16.0), ..Positioned::default() }, live));
        let time = text(cx, "00:01:15".into(), "duration_text");
        let time = tag(cx, "duration_bg", time);
        layers.push(compose::positioned(&mut cx.tree, Positioned { right: Some(16.0), top: Some(16.0), ..Positioned::default() }, time));
        let glyph = icon(cx, "stop").unwrap_or_else(|| compose::sized_box(&mut cx.tree, None, None, None));
        let bg = argb(cx, p, "stop_bg");
        let stop = round(cx, 64.0, bg, glyph);
        let stop = compose::center(&mut cx.tree, Some(stop));
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(0.0), right: Some(0.0), bottom: Some(16.0), ..Positioned::default() }, stop));
    } else {
        let glyph = icon(cx, "flip").unwrap_or_else(|| compose::sized_box(&mut cx.tree, None, None, None));
        let bg = argb(cx, p, "flip_bg");
        let flip = round(cx, 48.0, bg, glyph);
        layers.push(compose::positioned(&mut cx.tree, Positioned { left: Some(16.0), bottom: Some(16.0), ..Positioned::default() }, flip));
        let mut parts = vec![];
        if let Some(i) = icon(cx, "start") {
            parts.push(i);
            parts.push(compose::sized_box(&mut cx.tree, Some(8.0), None, None));
        }
        let label = crate::render::resolve_text(cx.project, cx.rt, &ws::text(p, K, "start_text"));
        parts.push(text(cx, label, "start_text"));
        let row = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: MainAxisAlignment::Center, cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() }, &parts);
        let center = compose::center(&mut cx.tree, Some(row));
        let dim = |key: &str| match ws::raw(p, K, key).trim() { "inf" => Some(f64::INFINITY), "" => None, _ => Some(num(p, key)) };
        let (w, h) = (dim("start_w"), dim("start_h"));
        let radius = num(p, "start_radius");
        let border_w = num(p, "start_border_w");
        let elevation = num(p, "start_elevation");
        let shadows = if elevation > 0.0 { vec![BoxShadow { color: 0x3300_0000, dx: 0.0, dy: elevation / 2.0, blur_radius: elevation * 2.0, spread_radius: 0.0 }] } else { vec![] };
        let decoration = Decoration { color: Some(argb(cx, p, "start_fill")), border: (border_w > 0.0).then(|| Border::all(border_w, argb(cx, p, "start_border"))), border_radius: Some([radius; 4]), shadows, ..Decoration::default() };
        let start = compose::container(&mut cx.tree, compose::ContainerSpec { width: w, height: h, decoration: Some(decoration), child: Some(center), ..Default::default() });
        layers.push(compose::positioned(&mut cx.tree, Positioned { right: Some(16.0), bottom: Some(16.0), ..Positioned::default() }, start));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec { fit: StackFit::Expand, ..StackSpec::default() }, &layers);
    let radius = ws::opt(p, K, "radius").unwrap_or(0.0) as f64;
    let clipped = compose::proxy(&mut cx.tree, Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(stack), "ClipRRect");
    match cx.dimension(p, "height", p.height_mode, p.height) {
        Some(h) => compose::sized_box(&mut cx.tree, None, Some(h), Some(clipped)),
        None => {
            let framed = compose::aspect_ratio(&mut cx.tree, 9.0 / 16.0, Some(clipped));
            compose::align(&mut cx.tree, Alignment::TOP_CENTER, Some(framed))
        }
    }
}
