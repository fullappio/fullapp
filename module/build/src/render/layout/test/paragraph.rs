use super::*;
use crate::render::layout::geom::{Offset, TextBaseline};
use crate::render::layout::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
use crate::render::layout::text::fixed::FixedTextEngine;
use crate::render::layout::text::{ParagraphSpec, Span, Strut, TextAlign};
use crate::render::layout::tree::Overflow;
use std::rc::Rc;

fn para(t: &mut BoxTree, spec: ParagraphSpec) -> BoxId {
    crate::render::layout::compose::text(t, &FixedTextEngine, spec)
}

fn set_spec(t: &mut BoxTree, b: BoxId, spec: ParagraphSpec) {
    t.set_prim(b, Prim::Paragraph(Rc::new(ParagraphBox::text(&FixedTextEngine, spec))));
}

#[test]
fn list_body_and_paragraph_intrinsics() {
    let mut t = BoxTree::new();
    let mut span = Span::new("Hello World", 14.0);
    span.height = Some(1.0);
    let p = para(&mut t, ParagraphSpec::new(vec![span]));
    let text_width = max_w(&mut t, p, INF);
    let one_line = min_h(&mut t, p, INF);
    let constrained_width = text_width * 0.9;
    let wrapped_width = min_w(&mut t, p, INF);
    let two_lines = min_h(&mut t, p, constrained_width);
    let many_lines = min_h(&mut t, p, 0.0);
    assert!(wrapped_width > 0.0);
    assert!(wrapped_width < text_width);
    assert!(one_line < two_lines);
    assert!(two_lines < one_line * 3.0);
    assert!(many_lines > two_lines);
    assert_eq!(max_h(&mut t, p, INF), one_line);
    assert_eq!(max_h(&mut t, p, constrained_width), two_lines);
    assert_eq!(max_h(&mut t, p, 0.0), many_lines);
}

#[test]
fn text_scaler_affects_intrinsics() {
    let mut t = BoxTree::new();
    let p = para(&mut t, ParagraphSpec::plain("Hello World", 10.0));
    assert_eq!(max_w(&mut t, p, INF), 110.0);
    set_spec(&mut t, p, ParagraphSpec { text_scale: 2.0, ..ParagraphSpec::plain("Hello World", 10.0) });
    assert_eq!(max_w(&mut t, p, INF), 220.0);
}

#[test]
fn max_lines_affects_intrinsics() {
    let mut t = BoxTree::new();
    let text = ["A"; 5].join("\n");
    let p = para(&mut t, ParagraphSpec::plain(&text, 10.0));
    assert_eq!(max_h(&mut t, p, INF), 50.0);
    set_spec(&mut t, p, ParagraphSpec { max_lines: Some(1), ..ParagraphSpec::plain(&text, 10.0) });
    assert_eq!(max_h(&mut t, p, INF), 10.0);
}

#[test]
fn strut_style_affects_intrinsics() {
    let mut t = BoxTree::new();
    let p = para(&mut t, ParagraphSpec::plain("Hello World", 10.0));
    assert_eq!(max_h(&mut t, p, INF), 10.0);
    let strut = Strut { font_size: Some(100.0), force_strut_height: true, ..Strut::default() };
    set_spec(&mut t, p, ParagraphSpec { strut: Some(strut), ..ParagraphSpec::plain("Hello World", 10.0) });
    assert_eq!(max_h(&mut t, p, INF), 100.0);
}

fn text_in(spec: ParagraphSpec, c: Constraints, p: impl FnOnce(ParagraphBox) -> ParagraphBox) -> (BoxTree, BoxId) {
    let mut t = BoxTree::new();
    let b = crate::render::layout::compose::paragraph(&mut t, p(ParagraphBox::text(&FixedTextEngine, spec)));
    layout_with(&mut t, b, Some(c), Alignment::TOP_LEFT);
    (t, b)
}

#[test]
fn width_basis_parent_takes_the_max_width_once_wrapped() {
    let (t, b) = text_in(ParagraphSpec::plain("aaaa bbbb cccc", 10.0), Constraints::max(100.0, INF), |p| p);
    assert_eq!(t.size(b), Size::new(100.0, 20.0));
    let (t, b) = text_in(ParagraphSpec::plain("aaaa", 10.0), Constraints::max(100.0, INF), |p| p);
    assert_eq!(t.size(b), Size::new(40.0, 10.0));
}

#[test]
fn width_basis_longest_line() {
    let (t, b) = text_in(ParagraphSpec::plain("aaaa bbbb cccc", 10.0), Constraints::max(100.0, INF), |p| ParagraphBox {
        width_basis: TextWidthBasis::LongestLine,
        ..p
    });
    assert_eq!(t.size(b), Size::new(90.0, 20.0));
}

#[test]
fn alignment_offset_within_the_content_width() {
    let spec = ParagraphSpec { align: TextAlign::Center, ..ParagraphSpec::plain("aaaa", 10.0) };
    let (t, b) = text_in(spec.clone(), Constraints::tight_for(Some(100.0), None), |p| p);
    assert_eq!(t.size(b).w, 100.0);
    let layout = t.node(b).text.clone().unwrap();
    assert_eq!(layout.paint_offset, Offset::new(0.0, 0.0));
    let (t, b) = text_in(spec.clone(), Constraints::max(100.0, INF), |p| p);
    assert_eq!(t.size(b).w, 40.0);
    assert_eq!(t.node(b).text.as_ref().unwrap().paint_offset, Offset::new(-30.0, 0.0));
    let p = ParagraphBox::text(&FixedTextEngine, spec);
    let layout = crate::render::layout::prim::paragraph::text_painter_layout(&p, 0.0, INF);
    assert_eq!(layout.lines.width(), 40.0);
    assert_eq!(layout.content_width, 40.0);
    assert_eq!(layout.paint_offset_x, 0.0);
}

#[test]
fn max_lines_and_ellipsis_overflow() {
    let spec = ParagraphSpec { max_lines: Some(1), ..ParagraphSpec::plain("aaaa bbbb", 10.0) };
    let (t, b) = text_in(spec, Constraints::max(60.0, INF), |p| ParagraphBox { overflow: TextOverflow::Ellipsis, ..p });
    assert_eq!(t.size(b), Size::new(60.0, 10.0));
    assert_eq!(t.node(b).overflow, Some(Overflow::Text { fade: false }));
    let (t, b) = text_in(ParagraphSpec::plain("aaaa bbbb", 10.0), Constraints::max(60.0, INF), |p| p);
    assert_eq!(t.size(b), Size::new(60.0, 20.0));
    assert_eq!(t.node(b).overflow, None);
}

#[test]
fn soft_wrap_false_does_not_wrap() {
    let (t, b) = text_in(ParagraphSpec::plain("aaaa bbbb", 10.0), Constraints::max(60.0, INF), |p| ParagraphBox {
        soft_wrap: false,
        overflow: TextOverflow::Fade,
        ..p
    });
    assert_eq!(t.size(b), Size::new(60.0, 10.0));
    assert_eq!(t.node(b).overflow, Some(Overflow::Text { fade: true }));
}

#[test]
fn paragraph_baselines() {
    let (mut t, b) = text_in(ParagraphSpec::plain("aaaa", 10.0), Constraints::max(100.0, INF), |p| p);
    assert_eq!(crate::render::layout::prim::actual_baseline(&mut t, b, TextBaseline::Alphabetic), Some(8.0));
    assert_eq!(crate::render::layout::prim::actual_baseline(&mut t, b, TextBaseline::Ideographic), Some(8.0));
    assert_eq!(dry_base(&mut t, b, Constraints::max(100.0, INF)), Some(8.0));
}
