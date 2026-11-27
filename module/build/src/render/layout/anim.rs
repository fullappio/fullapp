//! The widget animations (`FullAnimatedWidget`, src/inspector_animations.dart on flutter_animate 4.5.0) in the exact
//! canvas (conception § 3.5, wrapper 1): each effect is a proxy above the node's `KeyedSubtree` — an `Opacity` for
//! Fade, a `Transform` for Move, Scale, Rotate, Shake, the flips and the tilt (with their perspective), an
//! `ImageFiltered` blur for Blur, a `ColorFiltered` matrix for Saturate and Tint, a `ShaderMask` (`srcATop`) over a
//! `Padding(EdgeInsets.all(0.5))` for Shimmer — so it moves the paint and what T6 reads with `tester.getRect`; only
//! Shimmer's padding changes the layout, as flutter_animate's `ShimmerEffect.build` does whatever its value.
//!
//! When: only in Exact mode (the editor, Builder mode, shows the widget as designed). With the preview's clock
//! running (`BuildCx::time` > 0) the effects are where the clock has them, timed like the old renderer's preview;
//! otherwise the page is *at rest*, as the running app is once its animations are done (T6's `pumpAndSettle`, the
//! layout dump): a page-load effect at its end (at its start again after a reverse that doesn't loop), an action's
//! effect at its start if « Apply Initial State » holds it there, else absent (FlutterFlow's `animateOnActionTrigger`:
//! the plain widget until it is triggered). The usual animations end where the widget was designed, so at rest they
//! change nothing.

use super::build::{BuildCx, Mode};
use super::compose;
use super::geom::Alignment;
use super::tree::{BoxId, GradientKind, MaskBlend, Paint, ShaderGradient, Sweep, Transform};
use crate::core::model::{AnimTrigger, Animation, Effect, Node};

/// The effect's value of a field, or the panel's default for it.
fn number(cx: &BuildCx, a: &Animation, key: &str) -> f64 {
    let default = crate::editor::property::inspector::animation_fields_for(a).iter().find(|f| f.0 == key).map_or(0.0, |f| f.2);
    crate::editor::property::inspector::animation_number(a, key, default as f32, cx.project, cx.rt) as f64
}

/// The effect's delay or duration (ms), maybe from a variable.
fn timing(cx: &BuildCx, a: &Animation, key: &str, default: u32) -> f64 {
    crate::editor::property::inspector::animation_number(a, key, default as f32, cx.project, cx.rt) as f64
}

/// The effect's colour (Tint, Shimmer: `e['color']`, ARGB), as exported: black for a Tint in the original's units, white
/// otherwise when unset.
fn color(cx: &BuildCx, a: &Animation) -> u32 {
    let unset = if a.effect == Effect::Tint && a.settings.original_units { 0xFF00_0000 } else { 0xFFFF_FFFF };
    let Some(input) = a.settings.values.get("color") else { return unset };
    let text = input
        .variable
        .as_ref()
        .and_then(|b| crate::editor::data::variable_sources::evaluate(b, Some(cx.project), cx.rt, egui::Vec2::ZERO, false))
        .unwrap_or_else(|| input.value.clone());
    // `state_literal(VarType::Color, …)`: six digits are opaque, anything unreadable is black.
    let hex = text.trim().trim_start_matches('#').trim_start_matches("0x");
    let hex = if hex.len() == 6 { format!("FF{hex}") } else { hex.to_string() };
    u32::from_str_radix(&hex, 16).unwrap_or(0xFF00_0000)
}

/// What one effect puts above the widget, innermost first.
enum Layer {
    Paint(Paint, &'static str),
    /// Shimmer's `Padding(padding: EdgeInsets.all(0.5))`.
    Padding(f64),
}

/// The layers of one effect at curved progress `e` (none when it does nothing and adds no box).
fn effect(cx: &BuildCx, a: &Animation, e: f64) -> Vec<Layer> {
    match a.effect {
        Effect::Shimmer => {
            // `ShimmerEffect(color:, angle: angle × radiansPerDegree)`, begin 0, end 1: the padding always, the
            // band swept out of the box at both ends.
            vec![Layer::Padding(0.5), Layer::Paint(shimmer(e, number(cx, a, "angle").to_radians(), color(cx, a)), "ShaderMask")]
        }
        _ => paint(cx, a, e).into_iter().collect(),
    }
}

/// The paint of one effect at curved progress `e`; `None` when it does nothing.
fn paint(cx: &BuildCx, a: &Animation, e: f64) -> Option<Layer> {
    let lerp = |b: &str, en: &str| {
        let b = number(cx, a, b);
        b + (number(cx, a, en) - b) * e
    };
    let center = Alignment::CENTER;
    let tr = |m: Transform| (m.matrix != Transform::IDENTITY || m.perspective != [0.0; 2]).then_some(Layer::Paint(Paint::Transform(m), "Transform"));
    match a.effect {
        Effect::Fade => {
            let o = lerp("begin", "end").clamp(0.0, 1.0);
            (o < 1.0).then_some(Layer::Paint(Paint::Opacity(o), "Opacity"))
        }
        Effect::Slide => tr(Transform::translate(lerp("beginX", "endX"), lerp("beginY", "endY"))),
        // `_normalizeScale`.
        Effect::Scale => tr(Transform::scale(lerp("beginX", "endX").max(0.000001), lerp("beginY", "endY").max(0.000001), center)),
        Effect::Rotate => tr(Transform::rotate(lerp("begin", "end") * 2.0 * std::f64::consts::PI, center)),
        Effect::Shake => {
            // `sin(value × count × 2π)`, count = round(duration in seconds × hz); rotate, then translate outside it.
            let count = (timing(cx, a, "duration", a.duration_ms) / 1000.0 * number(cx, a, "hz")).round();
            let v = (e * count * 2.0 * std::f64::consts::PI).sin();
            let rot = Transform::rotate(number(cx, a, "rotation").to_radians() * v, center);
            let mov = Transform::translate(number(cx, a, "offsetX") * v, number(cx, a, "offsetY") * v);
            // Both as one matrix around the centre: translate · rotate.
            let m = super::tree::concat(mov.matrix, rot.matrix);
            tr(Transform { matrix: m, ..rot })
        }
        Effect::Flip if a.settings.original_units => {
            // FlipEffect (direction Axis.vertical, perspective 1): `Matrix4(…, 0.002 × perspective at (3, 2), …)
            // ..rotateX(value × π)`, left alone at 0.
            let v = lerp("begin", "end");
            if v == 0.0 { None } else { tr(Transform::tilt(v * std::f64::consts::PI, 0.0, 0.002, center)) }
        }
        Effect::Flip | Effect::Tilt => {
            // `Matrix4.identity()..setEntry(3, 2, 0.001)..rotateX(x)..rotateY(y)` about the centre.
            let x = lerp("beginX", "endX").to_radians();
            let y = lerp("beginY", "endY").to_radians();
            tr(Transform::tilt(x, y, 0.001, center))
        }
        Effect::Blur => {
            // BlurEffect: `ImageFiltered(enabled: sigmaX > 0.01 || sigmaY > 0.01, ImageFilter.blur(…, TileMode.decal))`,
            // each sigma at least 0.01.
            let (sx, sy) = (lerp("beginX", "endX").max(0.01), lerp("beginY", "endY").max(0.01));
            (sx > 0.01 || sy > 0.01).then_some(Layer::Paint(Paint::Blur { sigma_x: sx, sigma_y: sy }, "ImageFiltered"))
        }
        Effect::Saturate => {
            // SaturateEffect(begin: begin / 100, end: end / 100): `getColorMatrix(saturation)`.
            let v = lerp("begin", "end") / 100.0;
            let (r0, g0, b0) = (0.33 * (1.0 - v), 0.59 * (1.0 - v), 0.11 * (1.0 - v));
            let m = [r0 + v, g0, b0, 0.0, 0.0, r0, g0 + v, b0, 0.0, 0.0, r0, g0, b0 + v, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
            (v != 1.0).then_some(Layer::Paint(Paint::ColorMatrix(m), "ColorFiltered"))
        }
        Effect::Tint => {
            // TintEffect(color:, begin / 100 and end / 100 in the original's units): `getTintMatrix(strength, color)`.
            let unit = if a.settings.original_units { 100.0 } else { 1.0 };
            let strength = lerp("begin", "end") / unit;
            let c = color(cx, a);
            let v = 1.0 - strength * (c >> 24) as f64 / 255.0;
            let ch = |shift: u32| ((c >> shift) & 0xFF) as f64 * (1.0 - v);
            let m = [v, 0.0, 0.0, 0.0, ch(16), 0.0, v, 0.0, 0.0, ch(8), 0.0, 0.0, v, 0.0, ch(0), 0.0, 0.0, 0.0, 1.0, 0.0];
            (v != 1.0).then_some(Layer::Paint(Paint::ColorMatrix(m), "ColorFiltered"))
        }
        Effect::Shimmer => None,
    }
}

/// A shimmer's `ShaderMask` at `ratio`: `LinearGradient(colors: [color at 0 opacity, color, color at 0 opacity],
/// transform: _SweepingGradientTransform(ratio:, angle:, scale: 1))` over its box, blended `srcATop`.
fn shimmer(ratio: f64, angle: f64, color: u32) -> Paint {
    let clear = color & 0x00FF_FFFF;
    let gradient = ShaderGradient {
        kind: GradientKind::Linear { begin: Alignment::CENTER_LEFT, end: Alignment::CENTER_RIGHT },
        colors: vec![clear, color, clear],
        stops: None,
        transform: Some(Sweep { ratio, angle, scale: 1.0 }),
    };
    Paint::ShaderMask(gradient, MaskBlend::SrcATop)
}

/// `top` (the node's outermost box) under its animations' proxies; the node's parent data moves to the new top.
pub fn wrap(cx: &mut BuildCx, n: &Node, top: BoxId) -> BoxId {
    if cx.mode != Mode::Exact || n.animations.is_empty() {
        return top;
    }
    let live = cx.time > 0.0;
    let mut out = top;
    for (k, action) in [(0usize, false), (1, true)] {
        let effects: Vec<&Animation> = n.animations.iter().filter(|a| (a.trigger == AnimTrigger::OnActionTrigger) == action).collect();
        if effects.is_empty() {
            continue;
        }
        let options = n.inspector.animation_options[k].clone();
        let started = if action { cx.rt.animation_starts.get(&n.id).copied() } else { Some(cx.anim_t0) };
        if started.is_none() && !(action && options.apply_initial) {
            continue;
        }
        let mut hidden = false;
        let mut layers = Vec::new();
        for a in effects {
            let t = match started {
                None => 0.0,
                Some(start) if live => {
                    let ms = (cx.time - start) * 1000.0 - timing(cx, a, "delay", a.delay_ms);
                    if ms < 0.0 && options.hide_before {
                        hidden = true;
                    }
                    let duration = timing(cx, a, "duration", a.duration_ms);
                    let elapsed = (ms / duration.max(1.0)).max(0.0);
                    if options.looping {
                        let t = elapsed % if options.reverse { 2.0 } else { 1.0 };
                        if options.reverse && t > 1.0 { 2.0 - t } else { t }
                    } else if options.reverse {
                        if elapsed > 1.0 { (2.0 - elapsed).clamp(0.0, 1.0) } else { elapsed }
                    } else {
                        elapsed.min(1.0)
                    }
                }
                // At rest: done (back at the start after a reverse that doesn't loop).
                Some(_) => {
                    if options.reverse && !options.looping { 0.0 } else { 1.0 }
                }
            };
            let e = crate::editor::property::inspector::curve(&a.settings.curve, t as f32) as f64;
            layers.extend(effect(cx, a, e));
        }
        // The first effect is the innermost (`Animate.build`).
        for l in layers {
            out = match l {
                Layer::Paint(p, name) => compose::proxy(&mut cx.tree, p, Some(out), name),
                Layer::Padding(v) => compose::padding(&mut cx.tree, super::geom::Edges::all(v), Some(out)),
            };
        }
        if hidden {
            out = compose::opacity(&mut cx.tree, 0.0, Some(out));
        }
    }
    if out != top {
        let pd = cx.tree.node(top).parent_data;
        cx.tree.node_mut(out).parent_data = pd;
        cx.tree.node_mut(top).parent_data.flex = 0;
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::render::layout::tree::{Paint, Transform};
    use crate::render::layout::{wrap, BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
    use crate::core::model::{AnimTrigger, Effect, Kind, Node, Project};

    /// The page-load animation of `effect` (its fields set) on a 100 × 50 Container: the paint and size of the top box
    /// of its effects, and the size of the box `getRect` measures (the `KeyedSubtree` under them).
    fn at_rest(effect: Effect, original_units: bool, values: &[(&str, &str)]) -> (Paint, Size, Size) {
        let mut p = Project::blank("Anim");
        let mut n = Node::new(Kind::Container);
        n.id = 4100;
        (n.props.width_mode, n.props.width, n.props.height_mode, n.props.height) =
            (crate::core::model::SizeMode::Fixed, 100.0, crate::core::model::SizeMode::Fixed, 50.0);
        let mut a = crate::editor::property::inspector::new_animation(effect, AnimTrigger::OnPageLoad);
        a.settings.original_units = original_units;
        for (k, v) in values {
            let ty = if *k == "color" { crate::core::model::VarType::Color } else { crate::core::model::VarType::Double };
            a.settings.values.insert((*k).into(), crate::core::bindings::Input::literal(ty, v.to_string()));
        }
        n.animations.push(a);
        p.pages[0].root.children = vec![n];
        let rt = crate::render::Runtime::default();
        let engine = crate::render::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(300.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
        let mut cx = BuildCx::new(&p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
        let root = wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
        crate::render::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(300.0, 800.0)));
        // The effects are above the node's outer box (its `KeyedSubtree`): the last one is the top.
        let outer = cx.nodes.iter().find(|b| b.id == 4100).unwrap().outer;
        let mut top = outer;
        while let Some(p) = cx.tree.node(top).parent.filter(|p| cx.tree.node(*p).origin.node.is_none()) {
            top = p;
        }
        let r = cx.tree.global_rect(outer);
        (cx.tree.node(top).paint.clone(), cx.tree.size(top), Size::new(r.w, r.h))
    }

    /// BlurEffect at its end (the panel's 4 × 4): an `ImageFiltered` blur; back at 0 it is disabled.
    #[test]
    fn blur_at_rest() {
        assert_eq!(at_rest(Effect::Blur, false, &[]).0, Paint::Blur { sigma_x: 4.0, sigma_y: 4.0 });
        assert_eq!(at_rest(Effect::Blur, false, &[("endX", "0"), ("endY", "0")]).0, Paint::None);
    }

    /// SaturateEffect (end / 100) and TintEffect (`getTintMatrix`): their colour matrices at rest.
    #[test]
    fn saturate_and_tint_at_rest() {
        let Paint::ColorMatrix(m) = at_rest(Effect::Saturate, false, &[("end", "50")]).0 else { panic!() };
        assert!((m[0] - (0.5 + 0.165)).abs() < 1e-12 && (m[1] - 0.295).abs() < 1e-12 && m[18] == 1.0, "{m:?}");
        assert_eq!(at_rest(Effect::Saturate, false, &[]).0, Paint::None);
        // Half strength of 50 %-opaque red, in the original's percent: v = 1 − 0.5 × 128 / 255.
        let Paint::ColorMatrix(m) = at_rest(Effect::Tint, true, &[("end", "50"), ("color", "#80FF0000")]).0 else { panic!() };
        let v = 1.0 - 0.5 * 128.0 / 255.0;
        assert!((m[0] - v).abs() < 1e-12 && (m[4] - 255.0 * (1.0 - v)).abs() < 1e-9 && m[9] == 0.0, "{m:?}");
    }

    /// ShimmerEffect always pads its child by 0.5 (`padding ?? defaultPadding`): the box `getRect` measures is 1 dp
    /// larger each way; its band, at rest, is swept out of the box.
    #[test]
    fn shimmer_pads_its_widget() {
        let (paint, outer, own) = at_rest(Effect::Shimmer, false, &[("angle", "30"), ("color", "#80FFFFFF")]);
        assert_eq!((outer, own), (Size::new(101.0, 51.0), Size::new(100.0, 50.0)));
        let (_, plain, _) = at_rest(Effect::Fade, false, &[]);
        assert_eq!(plain, Size::new(100.0, 50.0));
        let Paint::ShaderMask(g, crate::render::layout::tree::MaskBlend::SrcATop) = paint else { panic!("{paint:?}") };
        assert_eq!((g.colors.clone(), g.transform.map(|t| (t.ratio, t.scale))), (vec![0x80FF_FFFF & 0x00FF_FFFF, 0x80FF_FFFF, 0x00FF_FFFF], Some((1.0, 1.0))));
    }

    /// The tilt and the two-axis flip turn with their depth (`setEntry(3, 2, 0.001)`); FlipEffect in the original's
    /// units turns about the horizontal axis (`rotateX(value × π)`, 0.002).
    #[test]
    fn flips_and_tilt_have_depth() {
        let y = 20f64.to_radians();
        let Paint::Transform(t) = at_rest(Effect::Tilt, false, &[]).0 else { panic!() };
        assert_eq!(t, Transform::tilt(0.0, y, 0.001, crate::render::layout::geom::Alignment::CENTER));
        assert!((t.perspective[0] + 0.001 * y.sin()).abs() < 1e-15 && t.perspective[1] == 0.0 && (t.matrix[0] - y.cos()).abs() < 1e-15);
        let Paint::Transform(f) = at_rest(Effect::Flip, true, &[("end", "1.25")]).0 else { panic!() };
        let a = 1.25 * std::f64::consts::PI;
        assert!((f.matrix[3] - a.cos()).abs() < 1e-12 && f.matrix[0] == 1.0 && (f.perspective[1] - 0.002 * a.sin()).abs() < 1e-15 && f.perspective[0] == 0.0, "{f:?}");
        // Two whole flips end where the widget was designed.
        assert_eq!(at_rest(Effect::Flip, true, &[]).0, Paint::None);
    }
}
