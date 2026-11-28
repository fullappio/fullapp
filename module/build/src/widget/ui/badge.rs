use crate::core::model::{Node, TextAlignment};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Badge, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, Lay, HALF, ROW, UNDER, FIELD};
    use egui::{pos2, vec2, Id, Rect};
    use crate::core::model::VarType;
    fine::body(ui, |ui, lay: &mut Lay| {
        let ink = color(ui, Role::FormText);
        if fine::sub_head(ui, lay, Id::new(("badge-text", ctx.id)), &ff("Text"), ink, true) {
            fine::label(ui, ctx, lay.x, lay.y, &ff("Text"), Some(("text", VarType::String)));
            let field = Rect::from_min_size(pos2(lay.x, lay.y + UNDER), vec2(lay.w, FIELD));
            if !crate::editor::property::text_panel::bound_chip(ui, field, (ctx.id, "text"), ctx.bindings, "text") {
                if let Some(t) = fine::text_field(ui, field, Id::new(("badge-text-field", ctx.id)), ctx.props.text(), "") { *ctx.props.text_mut() = t; }
            }
            lay.next(ROW);
            fine::text_block(ui, lay, ctx, fine::TextBlock { styling: false, color: "White" });
        }
        let mut show = ctx.props.form().show_badge;
        if fine::check_row(ui, lay, ctx, &ff("Show Badge"), Some(("show_badge", VarType::Boolean)), &mut show) { ctx.props.form_mut().show_badge = show; }
        fine::label(ui, ctx, lay.col(0), lay.y, &ff("Badge Color"), Some(("fill", VarType::Color)));
        fine::label(ui, ctx, lay.col(1), lay.y, &ff("Elevation"), Some(("elevation", VarType::Double)));
        let color_r = Rect::from_min_size(pos2(lay.col(0), lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::editor::property::text_panel::bound_chip(ui, color_r, (ctx.id, "fill"), ctx.bindings, "fill") {
            let default = crate::core::model::ColorRef::theme("Primary");
            let mut c = ctx.props.fill().clone();
            let clear = c != default;
            if fine::color(ui, color_r, Id::new(("badge-color", ctx.id)), &mut c, ctx.theme, default, clear) { *ctx.props.fill_mut() = c; }
        }
        let elevation_r = Rect::from_min_size(pos2(lay.col(1), lay.y + UNDER), vec2(HALF, FIELD));
        if !crate::editor::property::text_panel::bound_chip(ui, elevation_r, (ctx.id, "elevation"), ctx.bindings, "elevation") {
            if let Some(v) = fine::number_field(ui, elevation_r, Id::new(("badge-elevation", ctx.id)), &fine::decimal(ctx.props.elevation())) { *ctx.props.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
        }
        lay.next(ROW);
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Position (Start or End)"));
        let bar = Rect::from_min_size(pos2(lay.x, lay.y + UNDER + 5.0), vec2(lay.w, FIELD));
        let at = if ctx.props.form().badge_start { 0 } else { 1 };
        if let Some(i) = fine::icon_bar(ui, bar, Id::new(("badge-pos", ctx.id)), &[('\u{e274}', ff("Start").as_str()), ('\u{e273}', ff("End").as_str())], at) { ctx.props.form_mut().badge_start = i == 0; }
        lay.next(ROW + 3.0);
        let mut padding = ctx.props.form().badge_padding;
        fine::padding_row(ui, lay, ctx, &ff("Padding"), "badge", &mut padding, false);
        if padding != ctx.props.form().badge_padding { ctx.props.form_mut().badge_padding = padding; }
        let mut animate = ctx.props.form().animate;
        if fine::switch_row(ui, lay, ctx, &ff("Animate"), Some(("animate", VarType::Boolean)), &mut animate, true) { ctx.props.form_mut().animate = animate; }
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, MaterialSpec};
    use crate::render::layout::prim::{ParagraphBox, StackSpec, TextOverflow, TextWidthBasis};
    use crate::render::layout::text::{ParagraphSpec, TextAlign};
    use crate::render::layout::tree::{Paint, Positioned};
    use crate::core::model::TextOverflowMode;
    let p = &n.props;
    let f = p.form();
    let child = n.children.first().map(|c| cx.child(c));
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let style = if p.style().is_empty() { "Title Small" } else { p.style().as_str() };
    let mut span = crate::render::layout::style::span_in(cx, p, style, text, crate::render::layout::style::BODY_MEDIUM);
    span.gradient = None;
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.text_scale = cx.media.text_scale;
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    let overflow = match p.text_overflow() {
        None | Some(TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let label = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent));
    cx.tree.node_mut(label).origin.flutter = "Text";
    let padded = compose::padding(&mut cx.tree, crate::render::layout::wrap::edges(f.badge_padding), Some(label));
    let fill = cx.color(p.fill());
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, circle: true, ..MaterialSpec::default() }, Some(padded));
    let mut badge = compose::opacity(&mut cx.tree, if f.show_badge { 1.0 } else { 0.0 }, Some(material));
    cx.tree.node_mut(badge).origin.flutter = "AnimatedOpacity";
    if f.animate {
        badge = compose::proxy(&mut cx.tree, Paint::None, Some(badge), "ScaleTransition");
    }
    let child = child.or_else(|| (!cx.preview()).then(|| {
        let mut span = crate::render::layout::style::span_in(cx, p, "Body Medium", "Add Here".to_string(), crate::render::layout::style::BODY_MEDIUM);
        span.color = Some(0xFF85_8A90);
        span.gradient = None;
        let mut spec = ParagraphSpec::new(vec![span]);
        spec.text_scale = cx.media.text_scale;
        let text = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, TextOverflow::Clip, TextWidthBasis::Parent));
        compose::padding(&mut cx.tree, crate::render::layout::geom::Edges::all(4.0), Some(text))
    }));
    let Some(child) = child else {
        cx.tree.node_mut(badge).origin.flutter = "Badge";
        return badge;
    };
    let at = if f.badge_start {
        Positioned { top: Some(-5.0), left: Some(-10.0), ..Positioned::default() }
    } else {
        Positioned { top: Some(-8.0), right: Some(-10.0), ..Positioned::default() }
    };
    let badge = compose::positioned(&mut cx.tree, at, badge);
    let b = compose::stack(&mut cx.tree, StackSpec { alignment: crate::render::layout::Alignment::CENTER, clip: false, ..StackSpec::default() }, &[child, badge]);
    cx.tree.node_mut(b).origin.flutter = "Badge";
    b
}
