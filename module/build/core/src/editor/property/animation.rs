//! The widget's Animations tab, as the original draws it (evidence/rubriques20261114/orig/06-animations):
//! the trigger switch, Preview / Preview All, the trigger's options with their tooltips, one card per
//! effect (curve, duration, delay and the effect's values, each a slider with a number box and a
//! "Set from variable" button, folding to a summary), the card's ⋮ menu (copy, copy all, delete,
//! delete all), Paste Animation / Paste All Animations, and "+ Add Animation" with its effect menu.

use crate::core::bindings::Input;
use crate::core::model::{AnimTrigger, Animation, Effect, VarType};
use ecolor::Color32;

pub const LUCIDE: &str = "lucide-light";
pub const CARD_BORDER: Color32 = Color32::from_rgb(0x2A, 0x2D, 0x33);
pub const RED: Color32 = Color32::from_rgb(0xE5, 0x48, 0x4D);

/// The effect menu's order (orig/06-animations/06).
pub const EFFECT_MENU: [Effect; 11] = [Effect::Fade, Effect::Slide, Effect::Scale, Effect::Rotate, Effect::Shake, Effect::Blur,
    Effect::Saturate, Effect::Tilt, Effect::Flip, Effect::Shimmer, Effect::Tint];

/// The name the panel shows (the saved effect of Slide is "Move").
pub fn effect_name(effect: Effect) -> &'static str { if effect == Effect::Slide { "Slide" } else { effect.label() } }

/// Each effect's Lucide icon, matched on the original's menu (orig/06-animations/06): blend,
/// move-right, scaling, rotate-cw, vibrate, droplets, contrast, rotate-3d, flip-horizontal-2,
/// sparkles, paint-bucket.
pub fn effect_icon(effect: Effect) -> char {
    match effect {
        Effect::Fade => '\u{e59c}', Effect::Slide => '\u{e490}', Effect::Scale => '\u{e2ec}', Effect::Rotate => '\u{e149}',
        Effect::Shake => '\u{e223}', Effect::Blur => '\u{e0b5}', Effect::Saturate => '\u{e09d}', Effect::Tilt => '\u{e2ea}',
        Effect::Flip => '\u{e35e}', Effect::Shimmer => '\u{e412}', Effect::Tint => '\u{e2e6}',
    }
}

/// The ⓘ beside each effect's name (hovered on the original, orig/06-animations/tip-*).
pub fn effect_info(effect: Effect) -> &'static str {
    match effect {
        Effect::Fade => "Animate widget opacity/transparency.",
        Effect::Slide => "Animate widget translation vertically, horizontally, or both.",
        Effect::Scale => "Animate widget size increase or decrease.",
        Effect::Rotate => "Animate widget rotation clockwise or anticlockwise.",
        Effect::Shake => "Applies shake effect to the widget, using translation, rotation, or both.\n\nNOTE: Shake effect doesn't work if duration is less than 1000ms.",
        Effect::Blur => "Animates a blur or un-blur effect on the widget.",
        Effect::Saturate => "Animates a color saturation effect on the widget.\n\nThe initial and final values can be a positive number, where \"0\" means \"fully de-saturated\" (ie. grayscale), \"1\" means \"normal saturation\", and values \"over 1\" will \"over-saturate\".",
        Effect::Tilt => "Animate widget tilt along horizontal or vertical axis.",
        Effect::Flip => "Applies a 2.5D card flip rotation effect.\n\nThe initial and final values specify the number of \"flips\". It's possible to do half turns as well. For example, '0.5' would be a 90 degree rotation (half a \"flip\").",
        Effect::Shimmer => "Applies shimmer effect on the widget with a particular color.\n\nNOTE: This does not work on web HTML renderer.",
        Effect::Tint => "Animates a color tint effect on the widget.\n\nThe initial and final values can be between 0 and 1, where \"0\" means \"no tint\" and \"1\" means \"100% tint\"\n\nNOTE: This does not work on web HTML renderer.",
    }
}

pub const CURVE_INFO: &str = "Curves dictate how the animation behaves over the specified duration. FullApp only displays the most common animation curves, and defaults to the most common Ease-In-Out animation curve.\n\nDetails of each animation curve are listed here: https://api.flutter.dev/flutter/animation/Curves-class.html";
pub const SATURATE_INITIAL: &str = "Saturation strength initially.\n\n0% indicates fully de-saturated\n100% indicates normal saturation\n(100% +) indicates over-saturated";
pub const SATURATE_FINAL: &str = "Saturation animates to this strength.\n\n0% indicates fully de-saturated\n100% indicates normal saturation\n(100% +) indicates over-saturated";

/// One line of an effect's card: a heading ("Horizontal Slide"), a value with its slider range, or
/// the colour of Tint and Shimmer.
pub enum Line { Heading(&'static str), Value { key: &'static str, label: &'static str, info: Option<&'static str>, default: f64, min: f64, max: f64 }, Color }

/// The lines of each effect's card, in the original's order with its labels, tooltips and slider
/// ranges (measured from the knobs' positions on orig/06-animations/90-97).
pub fn lines(effect: Effect) -> Vec<Line> {
    use Line::*;
    let v = |key, label, info, default, min, max| Value { key, label, info, default, min, max };
    match effect {
        Effect::Fade => vec![v("begin", "Initial Opacity", None, 0.0, 0.0, 1.0), v("end", "Final Opacity", None, 1.0, 0.0, 1.0)],
        Effect::Slide => vec![Heading("Horizontal Slide"), v("beginX", "Initial Position", None, 0.0, -2000.0, 2000.0), v("endX", "Final Position", None, 0.0, -2000.0, 2000.0),
            Heading("Vertical Slide"), v("beginY", "Initial Position", None, 0.0, -2000.0, 2000.0), v("endY", "Final Position", None, 0.0, -2000.0, 2000.0)],
        Effect::Scale => vec![
            v("beginX", "Initial Scale X", Some("The widget will start with this x-axis scale at the beginning of the animation."), 1.0, -5.0, 5.0),
            v("beginY", "Initial Scale Y", Some("The widget will start with this y-axis scale at the beginning of the animation."), 1.0, -5.0, 5.0),
            v("endX", "Final Scale X", Some("The widget will grow or shrink to this scale along x-axis."), 1.0, -5.0, 5.0),
            v("endY", "Final Scale Y", Some("The widget will grow or shrink to this scale along y-axis."), 1.0, -5.0, 5.0)],
        Effect::Rotate => vec![
            v("begin", "Initial Turns", Some("The number of turns the widget has initially.\n\nHere, 1 turn is 360 degrees."), 0.0, -5.0, 5.0),
            v("end", "Final Turns", Some("The widget will animate to this number of turns.\n\nHere, 1 turn is 360 degrees."), 1.0, -5.0, 5.0)],
        Effect::Shake => vec![
            v("hz", "Frequency (Hz)", Some("Indicates approximately how many times to repeat the shake per second"), 10.0, 0.0, 12.0),
            v("offsetX", "Horizontal Offset (dx)", Some("Horizontal component of the shake offset.\n\nNegative values indicate the shake will start from the opposite side."), 0.0, -100.0, 100.0),
            v("offsetY", "Vertical Offset (dy)", Some("Vertical component of the shake offset.\n\nNegative values indicate the shake will start from the opposite side."), 0.0, -100.0, 100.0),
            v("rotation", "Rotation Angle (degrees)", Some("Indicates the angle upto which the shake rotation should extend on both sides."), 5.0, -360.0, 360.0)],
        Effect::Blur => vec![
            v("beginX", "Initial Radius X", Some("Blur radius value initially along X-axis.\n\nNOTE: Only positive values are supported"), 0.0, 0.0, 10.0),
            v("beginY", "Initial Radius Y", Some("Blur radius value initially along Y-axis.\n\nNOTE: Only positive values are supported"), 0.0, 0.0, 10.0),
            v("endX", "Final Radius X", Some("Animates upto this blur radius value along X-axis.\n\nNOTE: Only positive values are supported"), 4.0, 0.0, 10.0),
            v("endY", "Final Radius Y", Some("Animates upto this blur radius value along Y-axis.\n\nNOTE: Only positive values are supported"), 4.0, 0.0, 10.0)],
        Effect::Saturate => vec![v("begin", "Initial Strength (%)", Some(SATURATE_INITIAL), 0.0, 0.0, 200.0), v("end", "Final Strength (%)", Some(SATURATE_FINAL), 100.0, 0.0, 200.0)],
        // "Horizontal" tilts around the vertical axis: its final 20° is the saved endY.
        Effect::Tilt => vec![Heading("Horizontal Tilt"), v("beginY", "Initial Tilt (degrees)", None, 0.0, -180.0, 180.0), v("endY", "Final Tilt (degrees)", None, 20.0, -180.0, 180.0),
            Heading("Vertical Tilt"), v("beginX", "Initial Tilt (degrees)", None, 0.0, -180.0, 180.0), v("endX", "Final Tilt (degrees)", None, 0.0, -180.0, 180.0)],
        Effect::Flip => vec![
            v("begin", "Initial Flip", Some("The number of flips the widget has initially.\n\nHere, 1 turn is 180 degrees."), 1.0, -5.0, 5.0),
            v("end", "Final Flips", Some("The widget will animate to this number of flips.\n\nHere, 1 turn is 180 degrees."), 2.0, -5.0, 5.0)],
        Effect::Shimmer => vec![Color, v("angle", "Angle (degrees)", Some("Indicates the angle of the gradient sweep"), 30.0, -360.0, 360.0)],
        Effect::Tint => vec![Color,
            v("begin", "Initial Strength (%)", Some("The strength of the color tint initially.\n\nNOTE: Value can be between 0% and 100%"), 0.0, 0.0, 100.0),
            v("end", "Final Strength (%)", Some("The color tint animates to this strength.\n\nNOTE: Value can be between 0% and 100%"), 100.0, 0.0, 100.0)],
    }
}

/// The default colour of Tint (black) and Shimmer (#80ffffff), as the original shows them.
pub fn default_color(effect: Effect) -> &'static str { if effect == Effect::Tint { "#FF000000" } else { "#80FFFFFF" } }

/// A number as the original's summaries print it: 0, 1, 0.5.
pub fn short(v: f64) -> String { if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") } }
/// A number as the original's boxes print it: 600.0, 0.0, 1.0.
pub fn boxed(v: f64) -> String { if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") } }

pub fn value_of(animation: &Animation, key: &str, default: f64) -> f64 {
    animation.settings.values.get(key).and_then(|i| i.value.parse().ok()).unwrap_or(match key {
        "duration" => animation.duration_ms as f64,
        "delay" => animation.delay_ms as f64,
        _ => default,
    })
}

pub fn default_of(effect: Effect, key: &str) -> f64 {
    lines(effect).iter().find_map(|l| match l { Line::Value { key: k, default, .. } if *k == key => Some(*default), _ => None }).unwrap_or(0.0)
}

/// A new effect, staggered after the others when "Apply same duration & delay" is off: its delay is
/// the sum of every earlier animation's delay and duration (orig/06-animations: 0, 600, 2200, 5000…).
pub fn added(effect: Effect, trigger: AnimTrigger, earlier: &[&Animation], staggered: bool) -> Animation {
    let mut a = crate::editor::property::inspector::new_animation(effect, trigger);
    if staggered { a.delay_ms = earlier.iter().map(|e| e.delay_ms + e.duration_ms).sum(); }
    if matches!(effect, Effect::Tint | Effect::Shimmer) {
        a.settings.values.insert("color".into(), Input::literal(VarType::Color, default_color(effect)));
    }
    a
}

/// The right-hand summary of a folded card (orig/06-animations/326-328).
pub fn summary(a: &Animation) -> [(&'static str, String); 2] {
    let g = |k: &str| value_of(a, k, default_of(a.effect, k));
    match a.effect {
        Effect::Fade | Effect::Flip => [("Initial", short(g("begin"))), ("Final", short(g("end")))],
        Effect::Shake => [("Offset", format!("({}, {}) px", short(g("offsetX")), short(g("offsetY")))), ("Angle", format!("{}°", short(g("rotation"))))],
        Effect::Slide => [("Initial", format!("({}, {}) px", short(g("beginX")), short(g("beginY")))), ("Final", format!("({}, {}) px", short(g("endX")), short(g("endY"))))],
        Effect::Rotate => {
            let turns = |v: f64| format!("{} {}", short(v), if v == 1.0 { "time" } else { "times" });
            [("Initial", turns(g("begin"))), ("Final", turns(g("end")))]
        }
        Effect::Saturate | Effect::Tint => [("Initial", format!("{}%", short(g("begin")))), ("Final", format!("{}%", short(g("end"))))],
        Effect::Scale => [("Initial", format!("({}x, {}x)", short(g("beginX")), short(g("beginY")))), ("Final", format!("({}x, {}x)", short(g("endX")), short(g("endY"))))],
        Effect::Blur => [("Initial", format!("({}, {})", short(g("beginX")), short(g("beginY")))), ("Final", format!("({}, {})", short(g("endX")), short(g("endY"))))],
        Effect::Tilt => [("Initial", format!("({}, {})°", short(g("beginY")), short(g("beginX")))), ("Final", format!("({}, {})°", short(g("endY")), short(g("endX"))))],
        Effect::Shimmer => [("Color", String::new()), ("Angle", format!("{}°", short(g("angle"))))],
    }
}

pub fn color_of(a: &Animation) -> Color32 {
    let hex = a.settings.values.get("color").map(|i| i.value.clone()).unwrap_or_else(|| default_color(a.effect).into());
    crate::setting::visual::hex_color(&hex, Color32::WHITE)
}

/// What the card's ⋮ menu, the paste buttons or the effect menu asked for.
pub enum Request { CopyOne(usize), CopyAll, Delete(usize), DeleteAll, PasteOne, PasteAll { replace: bool }, Add(Effect) }

#[derive(Clone, Default)]
pub struct Clipboard { pub one: Option<Animation>, pub all: Option<Vec<Animation>> }

/// The effects matching a search, best first. The original ranks by a fuzzy (Jaro-Winkler) score;
/// this ranks on the name's prefix as long as the query, which gives the original's lists for "sh",
/// "rotate", "tilt" and "tint" and close ones for the others.
pub fn search(query: &str) -> Vec<Effect> {
    let q = query.trim().to_lowercase();
    if q.is_empty() { return EFFECT_MENU.to_vec(); }
    let mut scored: Vec<(f64, usize, Effect)> = EFFECT_MENU.iter().enumerate().filter_map(|(i, e)| {
        let name: String = effect_name(*e).to_lowercase().chars().take(q.chars().count()).collect();
        let s = jaro_winkler(&q, &name);
        (s >= 0.62).then_some((s, i, *e))
    }).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, e)| e).collect()
}

pub fn jaro_winkler(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a == b { return 1.0; }
    if a.is_empty() || b.is_empty() { return 0.0; }
    let window = (a.len().max(b.len()) / 2).saturating_sub(1);
    let (mut ma, mut mb) = (vec![false; a.len()], vec![false; b.len()]);
    let mut matches = 0.0;
    for i in 0..a.len() {
        for j in i.saturating_sub(window)..(i + window + 1).min(b.len()) {
            if !mb[j] && a[i] == b[j] { ma[i] = true; mb[j] = true; matches += 1.0; break; }
        }
    }
    if matches == 0.0 { return 0.0; }
    let (mut t, mut k) = (0.0, 0);
    for i in 0..a.len() {
        if ma[i] { while !mb[k] { k += 1; } if a[i] != b[k] { t += 1.0; } k += 1; }
    }
    let j = (matches / a.len() as f64 + matches / b.len() as f64 + (matches - t / 2.0) / matches) / 3.0;
    let prefix = a.iter().zip(&b).take(4).take_while(|(x, y)| x == y).count() as f64;
    j + prefix * 0.1 * (1.0 - j)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_keeps_the_original_lists_it_matches() {
        assert_eq!(search("sh"), vec![Effect::Shake, Effect::Shimmer, Effect::Slide, Effect::Scale, Effect::Saturate]);
        assert_eq!(search("Rotate"), vec![Effect::Rotate]);
        assert_eq!(search("Tilt"), vec![Effect::Tilt, Effect::Tint]);
        assert_eq!(search("Tint"), vec![Effect::Tint, Effect::Tilt]);
        assert_eq!(search(""), EFFECT_MENU.to_vec());
    }
    #[test]
    fn new_effects_are_staggered_and_summaries_read_like_the_original() {
        let fade = added(Effect::Fade, AnimTrigger::OnActionTrigger, &[], true);
        let shake = added(Effect::Shake, AnimTrigger::OnActionTrigger, &[&fade], true);
        assert_eq!((shake.delay_ms, shake.duration_ms), (600, 1000));
        let slide = added(Effect::Slide, AnimTrigger::OnActionTrigger, &[&fade, &shake], true);
        assert_eq!(slide.delay_ms, 2200);
        assert_eq!(summary(&fade), [("Initial", "0".to_string()), ("Final", "1".to_string())]);
        assert_eq!(summary(&slide)[1].1, "(0, 0) px");
        let rotate = added(Effect::Rotate, AnimTrigger::OnActionTrigger, &[], true);
        assert_eq!(summary(&rotate), [("Initial", "0 times".to_string()), ("Final", "1 time".to_string())]);
        assert_eq!(summary(&added(Effect::Tilt, AnimTrigger::OnActionTrigger, &[], true))[1].1, "(20, 0)°");
        assert_eq!(summary(&added(Effect::Scale, AnimTrigger::OnActionTrigger, &[], true))[0].1, "(1x, 1x)");
        assert_eq!(summary(&added(Effect::Blur, AnimTrigger::OnActionTrigger, &[], true))[1].1, "(4, 4)");
        assert_eq!(default_color(Effect::Shimmer), "#80FFFFFF");
    }
}
