//! The engine's own cases for the leftovers of step 3 (conception § 3.14): AutoSizeText's search, `getRect` through
//! a transform, and the Skia layers (group opacity, shader mask).

use super::*;
use crate::render::layout::compose;
use crate::render::layout::geom::{Offset, Rect};
use crate::render::layout::paint::Op;
use crate::render::layout::prim::{ParagraphBox, TextOverflow};
use crate::render::layout::text::fixed::FixedTextEngine;
use crate::render::layout::text::{ParagraphSpec, Span};
use crate::render::layout::tree::{apply, GradientKind, MaskBlend, ShaderGradient, Transform};

fn auto(t: &mut BoxTree, text: &str, size: f64) -> BoxId {
    let b = ParagraphBox::auto_size(&FixedTextEngine, ParagraphSpec::plain(text, size), 12.0, INF, 1.0, TextOverflow::Clip);
    t.add_with(Prim::Paragraph(Rc::new(b)), &[])
}

/// auto_size_text: the largest whole size whose text fits, the minimum when none does, the style's own size when it
/// fits; a `LayoutBuilder` has no dry layout and no intrinsics.
#[test]
fn auto_size_text_picks_the_largest_size_that_fits() {
    // The test font's glyphs are squares of the font size: 10 letters at 15 are 150 wide, one line 15 high (larger
    // sizes wrap the word onto two lines, too high).
    let mut t = BoxTree::new();
    let b = auto(&mut t, "abcdefghij", 20.0);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(150.0, 15.0))));
    assert_eq!(t.size(b), Size::new(150.0, 15.0));
    // Two lines of « aaaa » / « bbbb » fit 25 high only at 12.
    let mut t = BoxTree::new();
    let b = auto(&mut t, "aaaa bbbb", 20.0);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(100.0, 25.0))));
    assert_eq!(t.size(b).h, 24.0);
    // Unbounded height: the text fits by wrapping, at its own size.
    let mut t = BoxTree::new();
    let b = auto(&mut t, "abcdefghij", 20.0);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(50.0, INF))));
    assert_eq!(t.size(b).w, 50.0);
    assert_eq!(t.node(b).text.as_ref().unwrap().lines.lines()[0].height, 20.0);
    // Nothing fits (too high even at the minimum): the minimum, 12.
    let mut t = BoxTree::new();
    let b = auto(&mut t, "abcdefghij", 20.0);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(100.0, 10.0))));
    assert_eq!(t.node(b).text.as_ref().unwrap().lines.lines()[0].height, 12.0);
    // Room enough: the style's size.
    let mut t = BoxTree::new();
    let b = auto(&mut t, "abc", 20.0);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(800.0, INF))));
    assert_eq!(t.size(b), Size::new(60.0, 20.0));
    assert_eq!(dry(&mut t, b, Constraints::loose(Size::new(800.0, INF))), Size::ZERO);
    assert_eq!(max_w(&mut t, b, INF), 0.0);
}

/// `tester.getRect` of a box under `Transform.rotate(angle: π / 2)` (around the centre): `Rect.fromPoints` of its two
/// corners taken through the matrix.
#[test]
fn rects_through_a_transform() {
    let mut t = BoxTree::new();
    let child = compose::sized_box(&mut t, Some(100.0), Some(50.0), None);
    let tr = compose::transform(&mut t, Transform::rotate(std::f64::consts::FRAC_PI_2, Alignment::CENTER), Some(child));
    let root = compose::align(&mut t, Alignment::TOP_LEFT, Some(tr));
    layout_root(&mut t, root, view());
    assert_eq!(t.transform_to_root(tr), None);
    let m = t.transform_to_root(child).expect("under a transform");
    let (a, b) = (apply(m, Offset::ZERO), apply(m, Offset::new(100.0, 50.0)));
    assert_eq!((a.x, a.y, b.x, b.y), (75.0, -25.0, 25.0, 75.0));
    // Scale 2 around the top left, then a translation.
    let mut t = BoxTree::new();
    let child = compose::sized_box(&mut t, Some(10.0), Some(10.0), None);
    let s = compose::transform(&mut t, Transform::scale(2.0, 3.0, Alignment::TOP_LEFT), Some(child));
    let tr = compose::transform(&mut t, Transform::translate(5.0, 7.0), Some(s));
    let root = compose::align(&mut t, Alignment::TOP_LEFT, Some(tr));
    layout_root(&mut t, root, view());
    let m = t.transform_to_root(child).unwrap();
    assert_eq!(apply(m, Offset::new(10.0, 10.0)), Offset::new(25.0, 37.0));
}

fn pixel(r: &crate::render::layout::paint_skia::LayerRaster, x: usize, y: usize) -> [u8; 4] {
    let i = (y * r.w + x) * 4;
    [r.rgba[i], r.rgba[i + 1], r.rgba[i + 2], r.rgba[i + 3]]
}

/// An opacity layer composites its content first (`saveLayer`): two opaque boxes over each other at 50 % show the
/// top one at half alpha, never the bottom one through it (egui's opacity per shape would).
#[test]
fn opacity_is_a_layer() {
    let r = Rect::new(0.0, 0.0, 4.0, 4.0);
    let ops = vec![
        Op::OpacityPush(0.5),
        Op::Fill { rect: r, radius: [0.0; 4], circle: false, color: 0xFFFF_0000 },
        Op::Fill { rect: r, radius: [0.0; 4], circle: false, color: 0xFF00_00FF },
        Op::OpacityPop,
    ];
    let raster = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 4, 4).unwrap();
    assert_eq!(pixel(&raster, 2, 2), [0, 0, 128, 128]);
}

/// simple_gradient_text's ShaderMask: white text modulated by the gradient over the box, left to right.
#[test]
fn shader_mask_modulates_by_the_gradient() {
    let r = Rect::new(0.0, 0.0, 10.0, 2.0);
    let gradient = ShaderGradient {
        kind: GradientKind::Linear { begin: Alignment::CENTER_LEFT, end: Alignment::CENTER_RIGHT },
        colors: vec![0xFFFF_0000, 0xFF00_00FF],
        stops: None,
        transform: None,
    };
    let ops = vec![
        Op::ShaderMaskPush { rect: r, gradient, blend: MaskBlend::Modulate },
        Op::Fill { rect: Rect::new(0.0, 0.0, 10.0, 1.0), radius: [0.0; 4], circle: false, color: 0xFFFF_FFFF },
        Op::ShaderMaskPop,
    ];
    let raster = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 10, 2).unwrap();
    let (left, right) = (pixel(&raster, 0, 0), pixel(&raster, 9, 0));
    assert!(left[0] > 200 && left[2] < 40, "{left:?}");
    assert!(right[2] > 200 && right[0] < 40, "{right:?}");
    // Outside the text: nothing.
    assert_eq!(pixel(&raster, 5, 1)[3], 0);
}

/// A span's root style: the paragraph's own (`ParagraphSpec::root`), else the first span's.
#[test]
fn root_style_of_a_paragraph() {
    let spec = ParagraphSpec::plain("a", 10.0);
    assert_eq!(spec.root_style().map(|s| s.font_size), Some(10.0));
    let spec = ParagraphSpec { root: Some(Span::new("", 30.0)), ..ParagraphSpec::new(vec![]) };
    // An empty paragraph takes the root's line height (the test font: the font size).
    let mut t = BoxTree::new();
    let b = compose::text(&mut t, &FixedTextEngine, spec);
    layout_box(&mut t, b, Some(Constraints::loose(Size::new(100.0, INF))));
    assert_eq!(t.size(b).h, 30.0);
}

/// flutter_animate's BlurEffect: `ImageFiltered(ImageFilter.blur(…, TileMode.decal))` spreads the box past its edges
/// and softens them.
#[test]
fn blur_layer_spreads_the_box() {
    let fill = Op::Fill { rect: Rect::new(10.0, 10.0, 10.0, 10.0), radius: [0.0; 4], circle: false, color: 0xFF00_00FF };
    let sharp = crate::render::layout::paint_skia::raster(std::slice::from_ref(&fill), 1.0, (0.0, 0.0), 30, 30).unwrap();
    let ops = vec![Op::BlurPush { sigma_x: 2.0, sigma_y: 2.0 }, fill, Op::FilterPop];
    let blurred = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 30, 30).unwrap();
    assert_eq!(pixel(&sharp, 8, 15)[3], 0);
    let edge = pixel(&blurred, 8, 15)[3];
    assert!(edge > 10 && edge < 200, "{edge}");
    assert!(pixel(&blurred, 15, 15)[3] > 200);
    assert!(pixel(&blurred, 10, 15)[3] < 255);
}

/// SaturateEffect at 0 (`getColorMatrix(0)`: 0.33 / 0.59 / 0.11 in each row) turns red grey; TintEffect at full
/// strength of opaque black (`getTintMatrix(1, black)`) turns it black; both keep the alpha.
#[test]
fn color_matrix_layers_recolour() {
    let fill = Op::Fill { rect: Rect::new(0.0, 0.0, 4.0, 4.0), radius: [0.0; 4], circle: false, color: 0xFFFF_0000 };
    let grey = [0.33, 0.59, 0.11, 0.0, 0.0, 0.33, 0.59, 0.11, 0.0, 0.0, 0.33, 0.59, 0.11, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let ops = vec![Op::ColorMatrixPush(grey), fill.clone(), Op::FilterPop];
    let r = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 4, 4).unwrap();
    let p = pixel(&r, 2, 2);
    assert!(p[0].abs_diff(84) <= 1 && p[0] == p[1] && p[1] == p[2] && p[3] == 255, "{p:?}");
    // Tint: v = 0, the colour's channels (0…255) as offsets.
    let tint = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 255.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let ops = vec![Op::ColorMatrixPush(tint), fill, Op::FilterPop];
    let r = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 4, 4).unwrap();
    assert_eq!(pixel(&r, 2, 2), [0, 0, 255, 255]);
}

/// ShimmerEffect's `ShaderMask` (`srcATop`): the white band lights the content where it passes (the box's centre at
/// ratio 0.5), never the transparent part of the box; at ratio 0 the band is outside the box.
#[test]
fn shimmer_mask_lights_only_the_content() {
    use crate::render::layout::geom::Alignment;
    let r = Rect::new(0.0, 0.0, 40.0, 20.0);
    let mask = |ratio: f64| {
        let gradient = ShaderGradient {
            kind: GradientKind::Linear { begin: Alignment::CENTER_LEFT, end: Alignment::CENTER_RIGHT },
            colors: vec![0x00FF_FFFF, 0xFFFF_FFFF, 0x00FF_FFFF],
            stops: None,
            transform: Some(crate::render::layout::tree::Sweep { ratio, angle: 30f64.to_radians(), scale: 1.0 }),
        };
        let ops = vec![
            Op::ShaderMaskPush { rect: r, gradient, blend: MaskBlend::SrcATop },
            Op::Fill { rect: Rect::new(0.0, 0.0, 40.0, 10.0), radius: [0.0; 4], circle: false, color: 0xFFFF_0000 },
            Op::ShaderMaskPop,
        ];
        crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 40, 20).unwrap()
    };
    let mid = mask(0.5);
    let lit = pixel(&mid, 20, 5);
    assert!(lit[0] == 255 && lit[1] > 200 && lit[3] == 255, "{lit:?}");
    assert_eq!(pixel(&mid, 20, 15)[3], 0);
    assert_eq!(pixel(&mask(0.0), 20, 5), [255, 0, 0, 255]);
}

/// A tilt's perspective (`Matrix4..setEntry(3, 2, 0.001)..rotateY(60°)`) is drawn with its depth: the near edge is
/// taller than the far one (an affine squash would keep both 100 high).
#[test]
fn perspective_layer_draws_with_depth() {
    let t = Transform::tilt(0.0, 60f64.to_radians(), 0.001, crate::render::layout::geom::Alignment::CENTER);
    let m = t.effective_projective(Offset::new(20.0, 20.0), Size::new(100.0, 100.0));
    let ops = vec![
        Op::PerspectivePush(m),
        Op::Fill { rect: Rect::new(20.0, 20.0, 100.0, 100.0), radius: [0.0; 4], circle: false, color: 0xFF00_00FF },
        Op::TransformPop,
    ];
    let r = crate::render::layout::paint_skia::raster(&ops, 1.0, (0.0, 0.0), 140, 140).unwrap();
    // Right edge at x ≈ 70 + 25 / 0.957, 52.2 high on each side; left edge at x ≈ 70 − 25 / 1.043, 47.9.
    assert_eq!(pixel(&r, 94, 19)[3], 255);
    assert_eq!(pixel(&r, 48, 19)[3], 0);
    assert_eq!(pixel(&r, 48, 70)[3], 255);
    // getRect agrees: the same corners through `Transform::project`.
    let tl = t.project(Offset::new(20.0, 20.0), Size::new(100.0, 100.0), Offset::new(20.0, 20.0));
    let p = crate::render::layout::tree::apply3(m, Offset::new(20.0, 20.0));
    assert!((tl.x - p.x).abs() < 1e-9 && (tl.y - p.y).abs() < 1e-9, "{tl:?} {p:?}");
}

/// A blurred layer holding an icon's glyph and a decoded picture is Skia's (`ImageFiltered`'s exact Gaussian), no
/// longer the egui backend's stand-in (16 faint copies); while the picture isn't decoded, it stays egui's.
#[test]
fn blurred_icon_and_picture_are_drawn_by_skia() {
    use crate::render::layout::paint_skia::{drawable, layer, raster_with, Pictures, Textures};
    let source = "t6-blur-test.png";
    let picture = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 255, 255]));
    let ops = vec![
        Op::BlurPush { sigma_x: 2.0, sigma_y: 2.0 },
        Op::Glyph { rect: Rect::new(4.0, 4.0, 24.0, 24.0), icon: "home".into(), size: 24.0, color: 0xFFFF_0000 },
        Op::Image { rect: Rect::new(40.0, 4.0, 24.0, 24.0), source: source.into(), fit: crate::core::model::ImageFit::Cover, radius: 4.0 },
        Op::FilterPop,
    ];
    let mut pictures = Pictures::new();
    assert!(!drawable(&ops, &pictures, &Textures::new()));
    pictures.insert(source.into(), (std::sync::Arc::new(picture.clone()), [4, 4]));
    assert!(drawable(&ops, &pictures, &Textures::new()));
    // Both painted, blurred: the glyph red and soft, the picture blue, spread past its box.
    let r = raster_with(&ops, &[], &pictures, &Textures::new(), 1.0, (0.0, 0.0), 72, 32).unwrap();
    let sharp = raster_with(&ops[1..3], &[], &pictures, &Textures::new(), 1.0, (0.0, 0.0), 72, 32).unwrap();
    let soft = |r: &crate::render::layout::paint_skia::LayerRaster| (0..32).flat_map(|y| (0..34).map(move |x| (x, y))).filter(|&(x, y)| (1..255).contains(&pixel(r, x, y)[3])).count();
    assert!((0..32).any(|y| (0..34).any(|x| pixel(&sharp, x, y)[3] == 255 && pixel(&sharp, x, y)[0] == 255)), "no glyph");
    assert!(soft(&r) > 2 * soft(&sharp), "the glyph isn't blurred: {} soft pixels, {} sharp", soft(&r), soft(&sharp));
    let middle = pixel(&r, 52, 16);
    assert!(middle[2] > 200 && middle[0] == 0 && middle[3] > 200, "{middle:?}");
    let spread = pixel(&r, 38, 16)[3];
    assert!(spread > 0 && spread < 128, "{spread}");
    // In the app: `layer` draws it once the picture is decoded, and leaves it to egui while it loads.
    let ctx = egui::Context::default();
    let drawn = |ctx: &egui::Context| {
        let mut drawn = false;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            drawn = layer(&ops, &[], &painter, egui::pos2(0.0, 0.0), 1.0);
        });
        drawn
    };
    assert!(!drawn(&ctx));
    crate::render::media::preset_pixels(&ctx, source, picture);
    assert!(drawn(&ctx));
}
