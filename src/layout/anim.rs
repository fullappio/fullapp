//! The widget animations (`FFAnimatedWidget`, src/inspector_animations.dart on flutter_animate 4.5.0) in the exact
//! canvas (conception § 3.5, wrapper 1): each effect is a proxy above the node's `KeyedSubtree` — an `Opacity` for
//! Fade, a `Transform` for Move, Scale, Rotate, Shake and the flips — so it moves the paint and what T6 reads with
//! `tester.getRect`, never the layout.
//!
//! When: only in Exact mode (the editor, Builder mode, shows the widget as designed). With the preview's clock
//! running (`BuildCx::time` > 0) the effects are where the clock has them, timed like the old renderer's preview;
//! otherwise the page is *at rest*, as the running app is once its animations are done (T6's `pumpAndSettle`, the
//! layout dump): a page-load effect at its end (at its start again after a reverse that doesn't loop), an action's
//! effect at its start if « Apply Initial State » holds it there, else absent. The usual animations end where the
//! widget was designed, so at rest they change nothing. Blur, Saturate, Shimmer and Tint only paint; they aren't
//! drawn yet. The flips' and tilt's perspective is drawn without its depth (the cosine of each axis's angle).

use super::build::{BuildCx, Mode};
use super::compose;
use super::geom::Alignment;
use super::tree::{BoxId, Paint, Transform};
use crate::model::{AnimTrigger, Animation, Effect, Node};

/// The effect's value of a field, or the panel's default for it.
fn number(cx: &BuildCx, a: &Animation, key: &str) -> f64 {
    let default = crate::inspector::animation_fields_for(a).iter().find(|f| f.0 == key).map_or(0.0, |f| f.2);
    crate::inspector::animation_number(a, key, default as f32, cx.project, cx.rt) as f64
}

/// The effect's delay or duration (ms), maybe from a variable.
fn timing(cx: &BuildCx, a: &Animation, key: &str, default: u32) -> f64 {
    crate::inspector::animation_number(a, key, default as f32, cx.project, cx.rt) as f64
}

/// The paint of one effect at curved progress `e`; `None` when it does nothing.
fn effect(cx: &BuildCx, a: &Animation, e: f64) -> Option<Paint> {
    let lerp = |b: &str, en: &str| {
        let b = number(cx, a, b);
        b + (number(cx, a, en) - b) * e
    };
    let center = Alignment::CENTER;
    let tr = |m: Transform| (m.matrix != Transform::IDENTITY).then_some(Paint::Transform(m));
    match a.effect {
        Effect::Fade => {
            let o = lerp("begin", "end").clamp(0.0, 1.0);
            (o < 1.0).then_some(Paint::Opacity(o))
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
            // FlipEffect: a turn of `value × π` about the vertical axis.
            let v = lerp("begin", "end") * std::f64::consts::PI;
            tr(Transform::scale(v.cos(), 1.0, center))
        }
        Effect::Flip | Effect::Tilt => {
            let x = lerp("beginX", "endX").to_radians();
            let y = lerp("beginY", "endY").to_radians();
            tr(Transform::scale(y.cos(), x.cos(), center))
        }
        Effect::Blur | Effect::Saturate | Effect::Shimmer | Effect::Tint => None,
    }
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
        let mut paints = Vec::new();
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
            let e = crate::inspector::curve(&a.settings.curve, t as f32) as f64;
            if let Some(p) = effect(cx, a, e) {
                paints.push(p);
            }
        }
        // The first effect is the innermost (`Animate.build`).
        for p in paints {
            let name = if matches!(p, Paint::Opacity(_)) { "Opacity" } else { "Transform" };
            out = compose::proxy(&mut cx.tree, p, Some(out), name);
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
