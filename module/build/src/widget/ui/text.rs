use crate::core::model::{Node, TextAlignment, TextOverflowMode};
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Text, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 3] = [
    Row::Editor(Editor::Custom(crate::editor::property::text_panel::properties)),
    Row::Editor(Editor::Custom(crate::editor::property::text_panel::gradient)),
    Row::Editor(Editor::Custom(crate::editor::property::text_panel::animation)),
];
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::Alignment;
    use crate::render::layout::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::render::layout::text::{ParagraphSpec, TextAlign};
    use crate::render::layout::tree::{GradientKind, Paint, ShaderGradient};
    let p = &n.props;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    let mut span = crate::render::layout::style::span(cx, p, text);
    let gradient = p.text_gradient().as_ref().map(|g| {
        let (begin, end) = match g.direction {
            crate::core::model::GradientDirection::Ltr => (Alignment::CENTER_LEFT, Alignment::CENTER_RIGHT),
            crate::core::model::GradientDirection::Rtl => (Alignment::CENTER_RIGHT, Alignment::CENTER_LEFT),
            crate::core::model::GradientDirection::Ttb => (Alignment::BOTTOM_CENTER, Alignment::TOP_CENTER),
            crate::core::model::GradientDirection::Btt => (Alignment::TOP_CENTER, Alignment::BOTTOM_CENTER),
        };
        let kind = if g.radial { GradientKind::Radial { center: Alignment::CENTER, radius: g.radius as f64 } } else { GradientKind::Linear { begin, end } };
        ShaderGradient { kind, colors: span.gradient.take().unwrap_or_default(), stops: None, transform: None }
    });
    if gradient.is_some() {
        span.color = Some(0xFFFF_FFFF);
    }
    let mut spec = ParagraphSpec::new(vec![span]);
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    spec.max_lines = (p.max_lines() > 0 && p.text_gradient().is_none()).then_some(p.max_lines() as u32);
    spec.text_scale = if gradient.is_some() { 1.0 } else { cx.media.text_scale };
    let overflow = match p.text_overflow() {
        None | Some(TextOverflowMode::Clip) => TextOverflow::Clip,
        Some(TextOverflowMode::Ellipsis) => TextOverflow::Ellipsis,
        Some(TextOverflowMode::Fade) => TextOverflow::Fade,
        Some(TextOverflowMode::Visible) => TextOverflow::Visible,
    };
    let paragraph = if p.auto_size() && gradient.is_none() {
        ParagraphBox::auto_size(cx.text, spec, p.min_font_size().map_or(12.0, |v| v as f64), f64::INFINITY, 1.0, overflow)
    } else {
        ParagraphBox::new(cx.text, spec, true, overflow, TextWidthBasis::Parent)
    };
    let mut b = compose::paragraph(&mut cx.tree, paragraph);
    let name = if p.text_gradient().is_some() { "Text" } else if p.auto_size() { "AutoSizeText" } else { "Text" };
    cx.tree.node_mut(b).origin.flutter = name;
    if let Some(g) = gradient {
        b = compose::proxy(&mut cx.tree, Paint::ShaderMask(g, crate::render::layout::tree::MaskBlend::Modulate), Some(b), "GradientText");
    }
    if p.text_animation().is_some() && p.text_gradient().is_none() && !p.auto_size() {
        b = compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(b), "AnimatedDefaultTextStyle");
    }
    if p.selectable() && !crate::export::codegen::app_text_selection(cx.project) {
        b = compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(b), "SelectionArea");
    }
    b
}
