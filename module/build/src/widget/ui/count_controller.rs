pub(crate) use crate::widget::count_controller::*;
use crate::export::codegen::Gen;
use crate::core::model::{Node, VarType};
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::CountController, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(count_limits))];
static SECTIONS: [Section; 4] = [
    Section::Titled("Style Properties", "decrement increment icon size color disabled", &[Row::Editor(Editor::Custom(style_properties))]),
    Section::Titled("Count Text Style", "text style font content padding", &[Row::Editor(Editor::Custom(count_text))]),
    Section::Titled("Container Properties", "width height fill border radius elevation", &[Row::Editor(Editor::Custom(container))]),
    Section::Untitled("gradient", &[Row::Editor(Editor::Custom(gradient))]),
];
fn count_limits(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let (value, step) = (ctx.props.value(), ctx.props.step());
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Initial Count"), Some(("value", VarType::Integer)), Some(value), true) { *ctx.props.value_mut() = v; }
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, &ff("Step Size"), None, Some(step), true) { *ctx.props.step_mut() = v; }
        lay.next(ROW);
        let p = &*ctx.props;
        let legacy = p.limit() && p.form().count_min.is_none() && p.form().count_max.is_none();
        let (min, max) = if legacy { (Some(p.min()), Some(p.max())) } else { (p.form().count_min, p.form().count_max) };
        let new_min = b::number(ui, lay, ctx, lay.x, HALF, &ff("Minimum"), Some(("count_min", VarType::Integer)), min, true);
        let new_max = b::number(ui, lay, ctx, r, HALF, &ff("Maximum"), Some(("count_max", VarType::Integer)), max, true);
        if new_min.is_some() || new_max.is_some() {
            let f = ctx.props.form_mut();
            f.count_min = new_min.unwrap_or(min);
            f.count_max = new_max.unwrap_or(max);
            *ctx.props.limit_mut() = false;
        }
        lay.next(ROW);
        lay.space(-2.0);
    });
}
fn style_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        lay.y += 6.0;
        for decrement in [true, false] {
          ui.push_id(decrement, |ui| {
            let (title, icon_key, color_key) = if decrement { ("Decrement Icon", "decrement_icon", "decrement_color") } else { ("Increment Icon", "increment_icon", "increment_color") };
            if b::sub_head(ui, lay, ctx, &ff(title), Some((icon_key, VarType::String))) {
                lay.y -= 4.0;
                let r = b::field(lay, lay.x, HALF).translate(egui::vec2(0.0, -22.0));
                let f = ctx.props.form_mut();
                let icon = if decrement { &mut f.decrement_icon } else { &mut f.increment_icon };
                b::icon(ui, r, ("cc-icon", title, ctx.id), icon, ctx.custom_icons, false);
                lay.next(32.0 - 9.0 + 6.0);
                let (key, size) = if decrement { ("control_icon_size", ctx.props.form().control_icon_size) } else { ("inc_icon_size", increment_size(ctx.props)) };
                if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Icon Size"), Some((key, VarType::Double)), Some(size), false) {
                    if decrement { ctx.props.form_mut().control_icon_size = v; } else { ctx.props.spec.insert("inc_icon_size".into(), v.to_string()); }
                }
                let mut c = if decrement { ctx.props.form().decrement_color.clone() } else { ctx.props.form().increment_color.clone() };
                let x = b::right(lay);
                if b::color(ui, lay, ctx, x, &ff("Icon Color"), Some((color_key, VarType::Color)), &mut c) {
                    if decrement { ctx.props.form_mut().decrement_color = c; } else { ctx.props.form_mut().increment_color = c; }
                }
                lay.next(ROW);
                if decrement { lay.space(6.0); }
            }
          });
        }
        let mut c = ctx.props.form().disabled_icon_color.clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Disabled Icon Color"), Some(("disabled_icon_color", VarType::Color)), &mut c) { ctx.props.form_mut().disabled_icon_color = c; }
        lay.next(ROW);
        lay.space(-14.0);
    });
}
fn count_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" });
        let mut pad = ctx.props.form().content_padding;
        if super::form_b::padding_at(ui, lay, ctx, &[ff("Content").as_str(), ff("Padding").as_str()], "cc-content-padding", &mut pad, 59.0) { ctx.props.form_mut().content_padding = pad; }
    });
}
fn container(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        let shape = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y - 2.0), egui::vec2(80.0, 32.0));
        let circle = ctx.props.circular();
        if let Some(i) = crate::editor::property::layout_props::bar(ui, egui::Id::new(("cc-shape", ctx.id)), shape, &[crate::studio::LUCIDE_SQUARE, '\u{e076}'], &[fullapp_i18n::t!("build-panel-count-controller-rectangular").as_str(), fullapp_i18n::t!("build-panel-count-controller-circular").as_str()], usize::from(circle)) {
            *ctx.props.circular_mut() = i == 1;
        }
        lay.next(31.0);
        b::size_pair(ui, lay, ctx);
        for (label, key) in [("Fill Color", "fill"), ("Border Color", "border_color")] {
            let mut c = if key == "fill" { ctx.props.fill().clone() } else { ctx.props.border_color().clone() };
            if b::color(ui, lay, ctx, lay.x, &ff(label), Some((key, VarType::Color)), &mut c) {
                if key == "fill" { *ctx.props.fill_mut() = c; } else { *ctx.props.border_color_mut() = c; }
            }
            lay.next(ROW);
        }
        if !ctx.props.circular() { b::radius(ui, lay, ctx); }
        let r = b::right(lay);
        let bw = (ctx.props.border_width() > 0.0).then_some(ctx.props.border_width());
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Border Width"), Some(("border_width", VarType::Double)), bw, false) { *ctx.props.border_width_mut() = v.unwrap_or(0.0).max(0.0); }
        let el = (ctx.props.elevation() > 0.0).then_some(ctx.props.elevation());
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, &ff("Elevation"), Some(("elevation", VarType::Double)), el, false) { *ctx.props.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
        lay.next(ROW);
        lay.space(-2.0);
    });
}
fn gradient(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let top = ui.cursor().top() - 1.0;
    let colors = crate::editor::property::layout_props::gradient_colors(ctx.props).len() as f32;
    let h = if ctx.props.gradient() { 371.0 + 68.0 * (colors - 2.0) } else { 53.0 };
    let at = crate::editor::property::layout_props::At { x, w, node: ctx.id };
    crate::editor::property::layout_props::container_gradient(ui, at, top, ctx.props, ctx.theme, ctx.bindings, ctx.choices);
    ui.allocate_exact_size(egui::vec2(w, (top + h - ui.cursor().top()).max(0.0)), egui::Sense::hover());
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::forms::{self as f, Dart};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let counter = d.child().unwrap_or_default();
    let count = f::rt_val(cx, n).and_then(|v| v.num).unwrap_or(n.props.value()) as i64;
    let icon = counter.num("iconSize").unwrap_or(24.0);
    let size = crate::render::layout::geom::Size::new(icon, icon);
    let minus = f::painted_leaf(cx, n, size, 0, "Icon");
    let label = f::dart_text(cx, counter.get("textStyle").unwrap_or(""), &count.to_string(), crate::render::layout::style::BODY_MEDIUM);
    let padding = counter.get("contentPadding").and_then(f::dart_edges).unwrap_or(crate::render::layout::geom::Edges::ltrb(12.0, 0.0, 12.0, 0.0));
    let label = compose::padding(&mut cx.tree, padding, Some(label));
    let inc = counter.num("incrementIconSize").unwrap_or(icon);
    let plus = f::painted_leaf(cx, n, crate::render::layout::geom::Size::new(inc, inc), 1, "Icon");
    cx.part(n.id, minus);
    cx.part(n.id, plus);
    let spec = crate::render::layout::prim::FlexSpec { main_axis_alignment: crate::render::layout::prim::MainAxisAlignment::SpaceEvenly, ..Default::default() };
    let inner = compose::flex(&mut cx.tree, spec, &[minus, label, plus]);
    let spec = ContainerSpec {
        width: d.get("width").and_then(|v| f::dart_len(cx, v)),
        height: d.get("height").and_then(|v| f::dart_len(cx, v)),
        decoration: d.get("decoration").map(|v| f::dart_box_decoration(cx, v)),
        child: Some(inner),
        ..ContainerSpec::default()
    };
    compose::container(&mut cx.tree, spec)
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let f = n.props.form();
    let (name, color) = if part == 0 { (&f.decrement_icon, &f.decrement_color) } else { (&f.increment_icon, &f.increment_color) };
    let size = if part == 0 { f.control_icon_size } else { increment_size(&n.props) }.max(1.0) * r.s;
    let at = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
    super::list_tile::paint_icon(r, name, at, r.color(color));
}
