pub(crate) use crate::widget::barcode::*;
use crate::core::model::formats::BARCODE_NEW_TEXT as NEW_TEXT;
use crate::core::model::Node;
use super::panel::{Editor, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Barcode, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];
impl crate::render::layout::prim::CustomBox for BarcodeBox {
    fn name(&self) -> &'static str {
        "RenderBarcode"
    }
    fn dry_layout(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        let (w, h) = match (c.max_w.is_finite(), c.max_h.is_finite()) {
            (true, true) => (c.max_w, c.max_h),
            (false, false) => (200.0, 100.0),
            (false, true) => (c.max_h * 2.0, c.max_h),
            (true, false) => (c.max_w, c.max_w / 2.0),
        };
        c.constrain(crate::render::layout::Size::new(w, h))
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::widget::barcode_codes::{self as codes, Element};
    use crate::render::layout::geom::{Offset, Rect};
    use crate::render::layout::paint::Op;
    use crate::render::layout::sketch::{self, Path, SketchPaint};
    use crate::render::layout::text::{ParagraphSpec, ShapedText, Span, TextAlign};
    use crate::render::layout::tree::{Decoration, DecorationPosition, Paint};
    use crate::render::layout::{build::Special, compose, prim::Prim, reserved, style};
    use crate::editor::property::widget_specs as ws;
    use std::sync::Arc;
    let p = &n.props;
    let k = n.kind;
    let (w, h) = (reserved::sheet_dim(cx, p, k, "w"), reserved::sheet_dim(cx, p, k, "h"));
    let label = if ws::text(p, k, "dims") == "1D Barcode" { ws::text(p, k, "type1") } else { ws::text(p, k, "type") };
    let constructor = TWO_D.iter().chain(ONE_D).find(|(l, _)| *l == label).map_or("qrCode", |(_, name)| name);
    let code = codes::Code::from_constructor(constructor).unwrap_or(codes::Code::Qr);
    let old_data = !p.spec.contains_key("value") && !p.bindings.contains_key("value") && (p.bindings.contains_key("text") || (!p.text().is_empty() && p.text() != NEW_TEXT));
    let data = cx.rt.resolve(&if old_data { p.text().clone() } else { ws::text(p, k, "value") });
    let color = |c: crate::core::model::ColorRef, unset: u32| if c == crate::core::model::ColorRef::None { unset } else { cx.color(&c) };
    let (fg, bg) = (color(ws::color(p, k, "fg"), 0xFF00_0000), color(ws::color(p, k, "bg"), 0));
    let draw_text = ws::on(p, k, "show_text");
    let base = style::material_span(String::new(), style::BODY_MEDIUM, None, 400, None);
    let shape = |cx: &crate::render::layout::BuildCx, span: Span, align: TextAlign| -> Arc<dyn ShapedText> {
        let mut spec = ParagraphSpec::new(vec![span]);
        spec.align = align;
        spec.max_lines = Some(1);
        spec.ellipsis = Some("...".into());
        spec.text_scale = cx.media.text_scale;
        cx.text.shape(&spec)
    };
    let mut texts: Vec<Arc<dyn ShapedText>> = Vec::new();
    let error: Option<sketch::SketchFn> = match codes::make(code, &data, 200.0, 100.0, draw_text, 14.0, 5.0) {
        Ok(elements) => {
            for e in elements {
                if let Element::Text { text, align, .. } = e {
                    let align = match align {
                        codes::TextAlign::Left => TextAlign::Left,
                        codes::TextAlign::Center => TextAlign::Center,
                        codes::TextAlign::Right => TextAlign::Right,
                    };
                    texts.push(shape(cx, Span { text, ..base.clone() }, align));
                }
            }
            None
        }
        Err(message) => Some(reserved::error_painter(cx, message)),
    };
    let painter: sketch::SketchFn = std::rc::Rc::new(move |rect: Rect| {
        let mut ops = Vec::new();
        if let Some(error) = &error {
            return error(rect);
        }
        let Ok(elements) = codes::make(code, &data, rect.w, rect.h, draw_text, 14.0, 5.0) else { return ops };
        let mut t = texts.iter();
        for e in elements {
            match e {
                Element::Bar { left, top, width, height } => {
                    let mut path = Path::new();
                    path.add_rect(Rect::new(rect.x + left, rect.y + top, width, height));
                    ops.push(sketch::path(path, SketchPaint::fill(fg)));
                }
                Element::Text { left, top, width, .. } => {
                    if let Some(shaped) = t.next() {
                        let lines = shaped.layout(width);
                        let y = rect.y + top + lines.alphabetic_baseline() - lines.height();
                        ops.push(Op::Text { origin: Offset::new(rect.x + left, y), lines });
                    }
                }
            }
        }
        ops
    });
    let painted = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(BarcodeBox)), None, "RenderBarcode");
    cx.special.insert(painted, Special::Sketch(painter));
    let background = Decoration { color: Some(bg), ..Decoration::default() };
    let decorated = compose::proxy(&mut cx.tree, Paint::Decoration(background, DecorationPosition::Background), Some(painted), "DecoratedBox");
    if w.is_none() && h.is_none() {
        return decorated;
    }
    compose::sized_box(&mut cx.tree, w, h, Some(decorated))
}
