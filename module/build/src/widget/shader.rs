use crate::export::codegen::{Gen, color, esc};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, WidgetProps};
use crate::render::shaders::{AnimationMode, PRESETS, Preset, ShaderSettings, TapAnimation, dart_double, default_params, preset};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, choice_from, choice_value, color_from, color_value, from};

pub static WRAPPER: WidgetSpec = WidgetSpec {
    kind: Kind::ShaderWrapper,
    label: "ShaderWrapper",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: Some("Shader Wrapper"),
    packages: &["material_palette"],
    stored: &["spec.implicit", "spec.implicit_curve", "spec.implicit_ms"],
    description: "A material_palette effect drawn over its one child (<Preset>ShaderWrap: Ripple, Burn, Smoke, Pixel Dissolve…, the tap \
        presets react to taps), or a custom fragment shader of the project (shaderMode asset: ShaderWrap with its uniforms); \
        without a child it wraps an empty Container. Its parameters, animation (continuous, implicit time or an explicit \
        curve), cache and tap settings.",
    props: &WRAPPER_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e2e0}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub static FILL: WidgetSpec = WidgetSpec {
    kind: Kind::ShaderFill,
    label: "ShaderFill",
    new: new_shader_fill_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: Some("Shader Fill"),
    packages: &["material_palette"],
    stored: &["spec.implicit", "spec.implicit_curve", "spec.implicit_ms"],
    description: "A material_palette effect filling its area (<Preset>ShaderFill in a LayoutBuilder: gradients, Marble Smear, Fur, Liquid \
        Patina, Metal Smoke…), or a custom fragment shader of the project (shaderMode asset: ShaderFill with its uniforms). Its \
        size is the widget's stored width / height (200 × 200 when new): a fixed one (a number, a share of the screen or its \
        variable), else the space the parent gives (200 when unbounded). Its parameters, animation, cache (on when new) and tap settings.",
    props: &FILL_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{e653}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_shader_fill_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    *p.shader_mut() = crate::render::shaders::fill_defaults();
}

pub const IMPORT: &str = "package:material_palette/material_palette.dart";

pub fn package_shaders(project: &crate::core::model::Project) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    for root in project.roots().into_iter() {
        root.walk(&mut |n| {
            if !matches!(n.kind, Kind::ShaderWrapper | Kind::ShaderFill) { return; }
            let s = n.props.shader();
            if s.custom && !s.asset.trim().is_empty() { return; }
            if let Some(preset) = preset(&s.preset) { out.insert(format!("packages/material_palette/shaders/{}", preset.frag)); }
        });
    }
    out.into_iter().collect()
}

pub fn uses_shaders(root: &Node) -> bool {
    root.any(&|n| matches!(n.kind, Kind::ShaderWrapper | Kind::ShaderFill))
}

const WRAP_PRESETS: &[&str] = &["RIPPLE", "CLICKABLE_RIPPLE", "BURN", "RADIAL_BURN", "TAPPABLE_BURN", "SMOKE", "RADIAL_SMOKE", "TAPPABLE_SMOKE", "PIXEL_DISSOLVE",
    "RADIAL_PIXEL_DISSOLVE", "TAPPABLE_PIXEL_DISSOLVE", "TAPPABLE_SLURP", "FUR_PLANAR_MASK", "IRIDESCENT_LIQUID", "KUWAHARA", "CREPUSCULAR_RAYS", "DITHER", "PEEL",
    "TURBULENCE_WRAP"];

const FILL_PRESETS: &[&str] = &["GRITTY_GRADIENT", "PERLIN_GRADIENT", "SIMPLEX_GRADIENT", "FBM_GRADIENT", "TURBULENCE_GRADIENT", "VORONOI_GRADIENT",
    "VORONOISE_GRADIENT", "RADIAL_GRITTY_GRADIENT", "RADIAL_PERLIN_GRADIENT", "RADIAL_SIMPLEX_GRADIENT", "RADIAL_FBM_GRADIENT", "RADIAL_TURBULENCE_GRADIENT",
    "RADIAL_VORONOI_GRADIENT", "RADIAL_VORONOISE_GRADIENT", "MARBLE_SMEAR", "FUR_PLANAR", "IRIDESCENT_LIQUID_FILL", "LIQUID_PATINA", "METAL_SMOKE"];

const MODES: &[(&str, &str)] = &[("Preset", "preset"), ("Shader Asset", "asset")];

const ANIMATION_MODES: &[(&str, &str)] = &[("Implicit", "implicit"), ("Continuous", "continuous"), ("Explicit", "explicit")];

const CURVES: &[(&str, &str)] = &[("Ease In", "easeIn"), ("Ease Out", "easeOut"), ("Ease In Out", "easeInOut"), ("Ease In Out Quint", "easeInOutQuint"),
    ("Linear", "linear"), ("Bounce Out", "bounceOut"), ("Elastic Out", "elasticOut")];

pub(crate) fn set_preset(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    let name: String = from("preset", v)?;
    if !name.is_empty() && preset(&name).is_none() {
        return Err(format!("\"preset\": {name:?} isn't a shader preset"));
    }
    if p.shader().preset != name {
        crate::render::shaders::set_preset(p.shader_mut(), &name);
    }
    Ok(())
}

fn params_value(s: &ShaderSettings) -> Value {
    if s.values == default_params(&s.preset).0 {
        return Value::Null;
    }
    json!(s.values.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
}

fn set_params(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    let s = p.shader_mut();
    match v {
        Value::Null => s.values = default_params(&s.preset).0,
        Value::Object(o) => {
            for (k, v) in o {
                let v: f64 = from("params", v)?;
                match s.values.iter_mut().find(|(name, _)| *name == k) {
                    Some(entry) => entry.1 = v,
                    None => s.values.push((k, v)),
                }
            }
        }
        v => s.values = from("params", v)?,
    }
    Ok(())
}

fn colors_value(s: &ShaderSettings) -> Value {
    if s.colors == default_params(&s.preset).1 {
        return Value::Null;
    }
    json!(s.colors.iter().map(|(k, c)| json!([k, color_value(c)])).collect::<Vec<_>>())
}

fn set_colors(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    let s = p.shader_mut();
    match v {
        Value::Null => s.colors = default_params(&s.preset).1,
        Value::Object(o) => {
            for (k, v) in o {
                let c = color_from("colors", v)?;
                match s.colors.iter_mut().find(|(name, _)| *name == k) {
                    Some(entry) => entry.1 = c,
                    None => s.colors.push((k, c)),
                }
            }
        }
        v => {
            let pairs: Vec<(String, Value)> = from("colors", v)?;
            s.colors = pairs.into_iter().map(|(k, c)| Ok((k, color_from("colors", c)?))).collect::<Result<_, String>>()?;
        }
    }
    Ok(())
}

fn curve_value(curve: &Option<String>) -> Value {
    curve.as_deref().map_or(Value::Null, |c| choice_value(CURVES, c))
}

fn curve_from(name: &str, v: Value) -> Result<Option<String>, String> {
    if v.is_null() { Ok(None) } else { choice_from(name, CURVES, v).map(Some) }
}

const CURVE_NAMES: &[&str] = &["easeIn", "easeOut", "easeInOut", "easeInOutQuint", "linear", "bounceOut", "elasticOut"];

macro_rules! shader_props {
    ($presets:expr) => {
        [
            PropSpec { name: "shaderMode", label: "Shader Mode", ty: PropType::Choice(&["preset", "asset"]), optional: false,
                help: "preset: one of material_palette's effects; asset: a fragment shader file of the project (shaderPath)", binding: None, fields: &["shader.custom"],
                get: |p| json!(if p.shader().custom { "asset" } else { "preset" }),
                set: |p, v| { p.shader_mut().custom = choice_from("shaderMode", MODES, v)? == "Shader Asset"; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "shaderPath", label: "Shader Asset", ty: PropType::Text, optional: false,
                help: "the .frag file of a custom shader (exported under assets/shaders/); empty: the preset is exported", binding: None, fields: &["shader.asset"],
                get: |p| json!(p.shader().asset), set: |p, v| { p.shader_mut().asset = from("shaderPath", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "uniforms", label: "Uniform", ty: PropType::Object, optional: false,
                help: "a custom shader's float uniforms, in order after the size and time ([0.5, 2.0])", binding: None, fields: &["shader.uniforms"],
                get: |p| json!(p.shader().uniforms), set: |p, v| { p.shader_mut().uniforms = from("uniforms", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "preset", label: "Preset", ty: PropType::Choice($presets), optional: false,
                help: "the effect; another preset starts from its default params and colors (\"\": Unset, exported as the first)", binding: None,
                fields: &["shader.preset"], get: |p| json!(p.shader().preset), set: set_preset, ff: None, dart: None },
            PropSpec { name: "params", label: "Parameters", ty: PropType::Object, optional: true,
                help: "the preset's numbers (ShaderParams values): null for its defaults, [[name, value], …] in order, or {name: value} to change some",
                binding: None, fields: &["shader.values"], get: |p| params_value(p.shader()), set: set_params, ff: None, dart: None },
            PropSpec { name: "colors", label: "Colors", ty: PropType::Object, optional: true,
                help: "the preset's colours (ShaderParams colors, a background colour among them): null for its defaults, [[name, colour], …] in order, or {name: colour} to change some",
                binding: None, fields: &["shader.colors"], get: |p| colors_value(p.shader()), set: set_colors, ff: None, dart: None },
            PropSpec { name: "interactive", label: "Interactive", ty: PropType::Bool, optional: true,
                help: "a tap preset reacts to taps (null: unset, not written, on in the panel)", binding: None, fields: &["shader.interactive"],
                get: |p| json!(p.shader().interactive), set: |p, v| { p.shader_mut().interactive = from("interactive", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "animationMode", label: "Time Animation Behavior", ty: PropType::Choice(&["implicit", "continuous", "explicit"]), optional: false,
                help: "continuous: the effect runs; implicit: frozen at time; explicit: played with curve, duration, delay…", binding: None,
                fields: &["shader.animation_mode"], get: |p| choice_value(ANIMATION_MODES, p.shader().animation_mode.label()),
                set: |p, v| {
                    let label = choice_from("animationMode", ANIMATION_MODES, v)?;
                    p.shader_mut().animation_mode = AnimationMode::ALL.into_iter().find(|m| m.label() == label).unwrap_or_default();
                    Ok(())
                }, ff: None, dart: None },
            PropSpec { name: "time", label: "Time", ty: PropType::Number, optional: false, help: "the time an implicit animation shows (0–10)", binding: None,
                fields: &["shader.time"], get: |p| json!(p.shader().time), set: |p, v| { p.shader_mut().time = from("time", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "curve", label: "Animation Curve", ty: PropType::Choice(CURVE_NAMES), optional: true, help: "an explicit animation's curve (null: unset)",
                binding: None, fields: &["shader.curve"], get: |p| curve_value(&p.shader().curve), set: |p, v| { p.shader_mut().curve = curve_from("curve", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "duration", label: "Duration (ms)", ty: PropType::Number, optional: true, help: "an explicit animation's duration in ms (null: 2000)",
                binding: None, fields: &["shader.duration_ms"], get: |p| json!(p.shader().duration_ms), set: |p, v| { p.shader_mut().duration_ms = from("duration", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "delay", label: "Delay (ms)", ty: PropType::Number, optional: true, help: "an explicit animation's delay in ms (null: 0)",
                binding: None, fields: &["shader.delay_ms"], get: |p| json!(p.shader().delay_ms), set: |p, v| { p.shader_mut().delay_ms = from("delay", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "loop", label: "Loop", ty: PropType::Bool, optional: false, help: "an explicit animation loops", binding: None, fields: &["shader.looping"],
                get: |p| json!(p.shader().looping), set: |p, v| { p.shader_mut().looping = from("loop", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "reverse", label: "Reverse", ty: PropType::Bool, optional: false, help: "an explicit animation plays backwards", binding: None,
                fields: &["shader.reverse"], get: |p| json!(p.shader().reverse), set: |p, v| { p.shader_mut().reverse = from("reverse", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "invert", label: "Invert", ty: PropType::Bool, optional: false, help: "an explicit animation's progress is inverted", binding: None,
                fields: &["shader.invert"], get: |p| json!(p.shader().invert), set: |p, v| { p.shader_mut().invert = from("invert", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "rangeStart", label: "Range Start", ty: PropType::Number, optional: true, help: "where an explicit animation starts (0–1; null: 0)",
                binding: None, fields: &["shader.range_start"], get: |p| json!(p.shader().range_start), set: |p, v| { p.shader_mut().range_start = from("rangeStart", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "rangeEnd", label: "Range End", ty: PropType::Number, optional: true, help: "where an explicit animation ends (0–1; null: 1)",
                binding: None, fields: &["shader.range_end"], get: |p| json!(p.shader().range_end), set: |p, v| { p.shader_mut().range_end = from("rangeEnd", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "persistTaps", label: "Persist Taps", ty: PropType::Bool, optional: true,
                help: "a tap preset keeps its tap effects after the touch ends (null: unset, not written)", binding: None, fields: &["shader.persist_taps"],
                get: |p| json!(p.shader().persist_taps), set: |p, v| { p.shader_mut().persist_taps = from("persistTaps", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapCurve", label: "Curve", ty: PropType::Choice(CURVE_NAMES), optional: true, help: "Tap Animation (tapConfig) of a tap preset: its curve (null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| curve_value(&p.shader().tap.curve), set: |p, v| { p.shader_mut().tap.curve = curve_from("tapCurve", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapDuration", label: "Duration (ms)", ty: PropType::Number, optional: true, help: "Tap Animation: its duration in ms (null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.duration_ms), set: |p, v| { p.shader_mut().tap.duration_ms = from("tapDuration", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapDelay", label: "Delay (ms)", ty: PropType::Number, optional: true, help: "Tap Animation: its delay in ms (null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.delay_ms), set: |p, v| { p.shader_mut().tap.delay_ms = from("tapDelay", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapReverse", label: "Reverse", ty: PropType::Bool, optional: true, help: "Tap Animation: played backwards (null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.reverse), set: |p, v| { p.shader_mut().tap.reverse = from("tapReverse", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapInvert", label: "Invert", ty: PropType::Bool, optional: true, help: "Tap Animation: progress inverted (null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.invert), set: |p, v| { p.shader_mut().tap.invert = from("tapInvert", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapRangeStart", label: "Range Start", ty: PropType::Number, optional: true, help: "Tap Animation: where it starts (0–1; null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.range_start), set: |p, v| { p.shader_mut().tap.range_start = from("tapRangeStart", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "tapRangeEnd", label: "Range End", ty: PropType::Number, optional: true, help: "Tap Animation: where it ends (0–1; null: unset)",
                binding: None, fields: &["shader.tap"], get: |p| json!(p.shader().tap.range_end), set: |p, v| { p.shader_mut().tap.range_end = from("tapRangeEnd", v)?; Ok(()) }, ff: None, dart: None },
            PropSpec { name: "cache", label: "Cache", ty: PropType::Bool, optional: true, help: "cache the shader's output (null: unset, not written)",
                binding: None, fields: &["shader.cache"], get: |p| json!(p.shader().cache), set: |p, v| { p.shader_mut().cache = from("cache", v)?; Ok(()) }, ff: None, dart: None },
        ]
    };
}

static WRAPPER_PROPS: [PropSpec; 26] = shader_props!(WRAP_PRESETS);

static FILL_PROPS: [PropSpec; 26] = shader_props!(FILL_PRESETS);

pub(crate) fn param_order(s: &ShaderSettings) -> Vec<(bool, usize)> {
    let mut out = Vec::new();
    if s.preset == "RIPPLE" {
        out.extend((0..s.colors.len()).map(|i| (true, i)));
        for key in ["origin1X", "origin1Y", "origin2X", "origin2Y", "frequency", "numWaves", "amplitude", "speed"] {
            if let Some(i) = s.values.iter().position(|(k, _)| k == key) { out.push((false, i)); }
        }
        return out;
    }
    if let Some(at) = s.values.iter().position(|(k, _)| k == "colorCount") {
        let count = (s.values[at].1.round().max(0.0) as usize).min(s.colors.len());
        out.extend((0..at).map(|i| (false, i)));
        out.extend((0..count).map(|i| (true, i)));
        out.extend((at..s.values.len()).map(|i| (false, i)));
        return out;
    }
    out.extend((0..s.colors.len()).map(|i| (true, i)));
    out.extend((0..s.values.len()).map(|i| (false, i)));
    out
}

fn tap_config(t: &TapAnimation) -> Option<String> {
    let ms = |v: f32| format!("Duration(milliseconds: ({}).round())", short(v));
    let mut parts = Vec::new();
    if let Some(v) = t.duration_ms { parts.push(format!("duration: {}", ms(v))); }
    if let Some(c) = &t.curve { parts.push(format!("curve: Curves.{}", crate::action::curve_name(c))); }
    if let Some(v) = t.delay_ms { parts.push(format!("delay: {}", ms(v))); }
    if let Some(v) = t.reverse { parts.push(format!("reverse: {v}")); }
    if let Some(v) = t.invert { parts.push(format!("invert: {v}")); }
    if let Some(v) = t.range_start { parts.push(format!("rangeStart: {}", short(v))); }
    if let Some(v) = t.range_end { parts.push(format!("rangeEnd: {}", short(v))); }
    (!parts.is_empty()).then(|| format!("ShaderAnimationConfig({})", parts.join(", ")))
}

fn custom_uniform_lines(s: &ShaderSettings, fill: bool) -> Vec<String> {
    s.uniforms.iter().map(|v| {
        let v = dart_double(*v as f64);
        if fill { format!("shader.setFloat(idx++, {v});") } else { format!("..setFloat({v})") }
    }).collect()
}

pub(crate) fn params(s: &ShaderSettings) -> Option<String> {
    let bound = |k: &str| BOUND.with(|b| b.borrow().iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()));
    let values: Vec<String> = s.values.iter().map(|(k, v)| format!("'{k}': {}", bound(k).map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| dart_double(*v)))).collect();
    let colors: Vec<String> = s.colors.iter().map(|(k, c)| format!("'{k}': {}", bound(k).unwrap_or_else(|| color(c)))).collect();
    let mut parts = Vec::new();
    if !values.is_empty() {
        parts.push(format!("values: {{{}}}", values.join(", ")));
    }
    if !colors.is_empty() {
        parts.push(format!("colors: {{{}}}", colors.join(", ")));
    }
    (!parts.is_empty()).then(|| format!("ShaderParams({})", parts.join(", ")))
}

fn properties(mut c: Call, s: &ShaderSettings, preset: &Preset, running: Option<&str>) -> Call {
    if let Some(params) = params(s) {
        c = c.arg("params", params);
    }
    c = match running {
        Some(flag) => c.arg("animationMode", format!("{flag} ? {} : ShaderAnimationMode.implicit", s.animation_mode.dart())),
        None => c.arg("animationMode", s.animation_mode.dart()),
    };
    if s.animation_mode == AnimationMode::Explicit {
        let mut parts = vec![format!("duration: Duration(milliseconds: ({:.1}).round())", s.duration_ms.unwrap_or(2000.0))];
        if let Some(curve) = &s.curve {
            parts.push(format!("curve: Curves.{}", crate::action::curve_name(curve)));
        }
        parts.push(format!("delay: Duration(milliseconds: ({:.1}).round())", s.delay_ms.unwrap_or(0.0)));
        if s.looping {
            parts.push("loop: true".into());
        }
        if s.reverse {
            parts.push("reverse: true".into());
        }
        if s.invert {
            parts.push("invert: true".into());
        }
        if let Some(v) = s.range_start {
            parts.push(format!("rangeStart: {}", short(v)));
        }
        if let Some(v) = s.range_end {
            parts.push(format!("rangeEnd: {}", short(v)));
        }
        c = c.arg("animationConfig", format!("ShaderAnimationConfig({})", parts.join(", ")));
    }
    if s.animation_mode == AnimationMode::Implicit {
        c = c.arg("time", short(s.time));
    }
    if let Some(cache) = s.cache {
        c = c.arg("cache", cache.to_string());
    }
    if preset.taps {
        if let Some(v) = s.interactive {
            c = c.arg("interactive", v.to_string());
        }
        if let Some(v) = s.persist_taps {
            c = c.arg("persistTaps", v.to_string());
        }
        if let Some(tap) = tap_config(&s.tap) {
            c = c.arg("tapConfig", tap);
        }
    }
    c
}

fn custom_properties(c: Call, s: &ShaderSettings, running: Option<&str>) -> Call {
    let plain = ShaderSettings { values: Vec::new(), colors: Vec::new(), ..s.clone() };
    properties(c, &plain, &PRESETS[2], running)
}

fn fill_dimension(g: &Gen, p: &WidgetProps, width: bool) -> String {
    let (key, mode, value) = if width { ("width", p.width_mode, p.width) } else { ("height", p.height_mode, p.height) };
    match g.dimension(p, key, mode, value).filter(|d| d != "double.infinity") {
        Some(d) => d,
        None if width => "constraints.maxWidth.isFinite ? constraints.maxWidth : 200.0".into(),
        None => "constraints.maxHeight.isFinite ? constraints.maxHeight : 200.0".into(),
    }
}

fn short(v: f32) -> String {
    dart_double(v.to_string().parse::<f64>().unwrap_or(v as f64))
}

thread_local! {
    static BOUND: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let s = p.shader();
    let bound: Vec<(String, String)> = s.values.iter().map(|(k, _)| k).chain(s.colors.iter().map(|(k, _)| k))
        .filter_map(|k| crate::core::bindings::dart_value(g.project, p, k).map(|v| (k.clone(), v))).collect();
    BOUND.with(|b| *b.borrow_mut() = bound);
    let running = crate::action::shader_animation_targets(g.project).contains(&n.id.to_string()).then(|| format!("(_shaderAnimRunning['{}'] ?? false)", n.id));
    let custom = s.custom && !s.asset.trim().is_empty();
    let path = || format!("'{}'", esc(&crate::render::media::export_path(s.asset.trim())));
    let preset = (!s.custom).then(|| preset(&s.preset)).flatten().filter(|p| p.fill == (n.kind == Kind::ShaderFill));
    if n.kind == Kind::ShaderWrapper {
        if !custom && preset.is_none() {
            return match g.child_block(n, ind) {
                Some(child) => Call::new("Container").children(child),
                None => Call::new("Container").arg("child", "Container()"),
            };
        }
        let c = if custom {
            let mut callback = vec![(Some(0), "uniformsCallback: (uniforms, size, time) {".to_string()), (Some(1), "uniforms".into()), (Some(2), "..setSize(size)".into())];
            let uniforms = custom_uniform_lines(s, false);
            if uniforms.is_empty() {
                callback.push((Some(2), "..setFloat(time);".into()));
            } else {
                callback.push((Some(2), "..setFloat(time)".into()));
                for (i, line) in uniforms.iter().enumerate() {
                    callback.push((Some(2), if i + 1 == uniforms.len() { format!("{line};") } else { line.clone() }));
                }
            }
            callback.push((Some(0), "},".into()));
            custom_properties(Call::new("ShaderWrap").arg("shaderPath", path()).arg_block(callback), s, running.as_deref())
        } else {
            let preset = preset.unwrap_or(&PRESETS[0]);
            properties(Call::new(preset.class), s, preset, running.as_deref())
        };
        return match g.child_block(n, ind) {
            Some(child) => c.children(child),
            None => c.arg("child", "Container()"),
        };
    }
    let size = Call::new("").arg("width", fill_dimension(g, p, true)).arg("height", fill_dimension(g, p, false));
    let fill = if !custom && preset.is_none() {
        Call { name: "Container".into(), ..size }
    } else if custom {
        let mut callback = vec![(Some(0), "uniformsCallback: (shader, size, time) {".to_string()), (Some(1), "var idx = 0;".into()),
            (Some(1), "shader.setFloat(idx++, size.width);".into()), (Some(1), "shader.setFloat(idx++, size.height);".into()), (Some(1), "shader.setFloat(idx++, time);".into())];
        callback.extend(custom_uniform_lines(s, true).into_iter().map(|line| (Some(1), line)));
        callback.push((Some(0), "},".into()));
        custom_properties(Call { name: "ShaderFill".into(), ..size }.arg("shaderPath", path()).arg_block(callback), s, running.as_deref())
    } else {
        let preset = preset.unwrap_or(&PRESETS[2]);
        properties(Call { name: preset.class.into(), ..size }, s, preset, running.as_deref())
    };
    let mut body = vec![(Some(0), "builder: (context, constraints) {".to_string())];
    let mut lines = vec![];
    fill.statement("return ").lines(0, &mut lines);
    body.extend(lines.into_iter().map(|(level, line)| (Some(level + 1), line)));
    body.push((Some(0), "},".into()));
    Call::new("LayoutBuilder").children(body)
}

pub(crate) struct ShaderFillBox {
    pub(crate) w: Option<f64>,
    pub(crate) h: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Project;
    use crate::editor::property::inspector::Fresh;

    #[test]
    fn the_presets_shaders_are_declared_where_the_package_loads_them() {
        let mut p = Project::blank("Shaders");
        let mut wrap = Node::new(Kind::ShaderWrapper);
        wrap.props.shader_mut().preset = "RIPPLE".into();
        let twice = wrap.cloned_fresh();
        let mut custom = Node::new(Kind::ShaderFill);
        custom.props.shader_mut().custom = true;
        custom.props.shader_mut().asset = "/tmp/glow.frag".into();
        p.pages[0].root.children = vec![wrap, twice, custom];
        assert_eq!(package_shaders(&p), vec!["packages/material_palette/shaders/ripple.frag".to_string()]);
        let pubspec = crate::export::codegen::pubspec(&p).text;
        assert!(pubspec.contains(&format!("  shaders:\n    - {}\n    - packages/material_palette/shaders/ripple.frag\n", crate::render::media::export_path("/tmp/glow.frag"))), "{pubspec}");
        assert_eq!(pubspec.matches("ripple.frag").count(), 1);
    }

    fn lines(s: &ShaderSettings, preset: &Preset, running: Option<&str>) -> Vec<String> {
        let mut out = vec![];
        properties(Call::new("X"), s, preset, running).lines(0, &mut out);
        out[1..out.len() - 1].iter().map(|(_, l)| l.clone()).collect()
    }

    #[test]
    fn settings_export_like_the_original() {
        let ripple = preset("RIPPLE").unwrap();
        let mut s = ShaderSettings::default();
        let got = lines(&s, ripple, None);
        assert!(got[0].starts_with("params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, "), "{}", got[0]);
        assert!(got[0].ends_with("colors: {'bgColor': Color(0xFF202329)}),"));
        assert_eq!(got[1], "animationMode: ShaderAnimationMode.continuous,");
        s.values.clear();
        s.colors.clear();
        assert_eq!(lines(&s, ripple, None), ["animationMode: ShaderAnimationMode.continuous,"]);
        s.animation_mode = AnimationMode::Explicit;
        s.looping = true;
        assert_eq!(lines(&s, ripple, None)[1], "animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (2000.0).round()), delay: Duration(milliseconds: (0.0).round()), loop: true),");
        let tappable = preset("TAPPABLE_BURN").unwrap();
        let mut t = ShaderSettings { values: vec![], colors: vec![], ..ShaderSettings::default() };
        assert!(!lines(&t, tappable, None).iter().any(|l| l.starts_with("tapConfig")));
        t.tap.duration_ms = Some(800.0);
        t.tap.invert = Some(true);
        assert_eq!(lines(&t, tappable, None).last().unwrap(), "tapConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (800.0).round()), invert: true),");
        assert!(!lines(&t, ripple, None).iter().any(|l| l.starts_with("tapConfig")));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        for (kind, spec, first) in [(Kind::ShaderWrapper, &WRAPPER, "RIPPLE"), (Kind::ShaderFill, &FILL, "GRITTY_GRADIENT")] {
            let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), spec.props.len());
            assert_eq!(props["preset"]["default"], json!(first));
            assert_eq!(props["preset"]["choices"].as_array().unwrap().len(), 19);
            assert_eq!((&props["params"]["default"], &props["colors"]["default"]), (&Value::Null, &Value::Null));
            assert_eq!((&props["shaderMode"]["default"], &props["animationMode"]["default"]), (&json!("preset"), &json!("continuous")));
            assert_eq!((&props["time"]["default"], &props["loop"]["default"], &props["tapCurve"]["default"]), (&json!(0.0), &json!(false), &Value::Null));
            assert!(props.values().all(|p| p.get("bindable").is_none()));
        }
        assert_eq!(crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ShaderWrapper).unwrap()["props"]["cache"]["default"], Value::Null);
        assert_eq!(crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ShaderFill).unwrap()["props"]["cache"]["default"], json!(true));
        assert!(PRESETS.iter().all(|p| if p.fill { FILL_PRESETS.contains(&p.id) } else { WRAP_PRESETS.contains(&p.id) }));
        assert_eq!(WRAP_PRESETS.len() + FILL_PRESETS.len(), PRESETS.len());
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Shaders");
        let mut wrapper = Node::new(Kind::ShaderWrapper);
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Hot".into();
        wrapper.children.push(text);
        let fill = Node::new(Kind::ShaderFill);
        let (wid, fid) = (wrapper.id, fill.id);
        p.pages[0].root.children = vec![wrapper, fill];
        let set = |p: &mut Project, id: u64, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, wid, json!({ "preset": "TAPPABLE_BURN", "params": { "speed": 0.5 }, "colors": { "fireColor": "Primary" }, "animationMode": "explicit",
            "curve": "bounceOut", "duration": 1200, "loop": true, "rangeEnd": 0.75, "interactive": false, "persistTaps": true, "tapDuration": 800, "tapInvert": true,
            "cache": false })).unwrap();
        set(&mut p, fid, json!({ "shaderMode": "asset", "shaderPath": "/tmp/glow.frag", "uniforms": [1.5, 2], "animationMode": "implicit", "time": 2.5 })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let shader = crate::render::media::export_path("/tmp/glow.frag");
        let expected = "            TappableBurnShaderWrap(
              params: ShaderParams(values: {'noiseScale': 18.29, 'edgeWidth': 1.0, 'glowIntensity': 4.01, 'speed': 0.5, 'burnRadius': 0.16, 'burnLifetime': 1.55}, colors: {'fireColor': context.appColors.primary}),
              animationMode: ShaderAnimationMode.explicit,
              animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (1200.0).round()), curve: Curves.bounceOut, delay: Duration(milliseconds: (0.0).round()), loop: true, rangeEnd: 0.75),
              cache: false,
              interactive: false,
              persistTaps: true,
              tapConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (800.0).round()), invert: true),
              child:
                Text('Hot',
";
        assert!(code.contains(expected), "{code}");
        let expected = format!("            LayoutBuilder(
              builder: (context, constraints) {{
                return ShaderFill(
                  width: 200.0,
                  height: 200.0,
                  shaderPath: '{shader}',
                  uniformsCallback: (shader, size, time) {{
                    var idx = 0;
                    shader.setFloat(idx++, size.width);
                    shader.setFloat(idx++, size.height);
                    shader.setFloat(idx++, time);
                    shader.setFloat(idx++, 1.5);
                    shader.setFloat(idx++, 2.0);
                  }},
                  animationMode: ShaderAnimationMode.implicit,
                  time: 2.5,
                  cache: true,
                );
              }},
            ),
");
        assert!(code.contains(&expected), "{code}");
        let stored = p.pages[0].root.find(wid).unwrap().props.shader();
        assert_eq!((stored.preset.as_str(), stored.values.iter().find(|(k, _)| k == "speed").map(|v| v.1), stored.curve.as_deref()), ("TAPPABLE_BURN", Some(0.5), Some("Bounce Out")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(wid).unwrap());
        assert_eq!((&view["props"]["preset"], &view["props"]["curve"], &view["props"]["tapInvert"]), (&json!("TAPPABLE_BURN"), &json!("bounceOut"), &json!(true)));
        assert_eq!(view["props"]["params"][3], json!(["speed", 0.5]));
        assert!(!view["props"].as_object().unwrap().contains_key("shader"), "{view}");
        set(&mut p, wid, json!({ "params": null, "colors": null })).unwrap();
        assert_eq!(p.pages[0].root.find(wid).unwrap().props.shader().values, default_params("TAPPABLE_BURN").0);
        set(&mut p, wid, json!({ "preset": "SMOKE" })).unwrap();
        assert_eq!(p.pages[0].root.find(wid).unwrap().props.shader().colors, default_params("SMOKE").1);
        let e = set(&mut p, wid, json!({ "preset": "Smoke" })).unwrap_err();
        assert!(e.contains("\"preset\": \"Smoke\" isn't a shader preset"), "{e}");
        let e = set(&mut p, wid, json!({ "curve": "fast" })).unwrap_err();
        assert!(e.contains("\"curve\" is one of easeIn"), "{e}");
        let e = set(&mut p, fid, json!({ "params": { "speed": "fast" } })).unwrap_err();
        assert!(e.contains("\"params\" can't be \"fast\""), "{e}");
    }

    #[test]
    fn unset_presets_fill_sizes_and_numbers_export_as_shown() {
        let mut p = Project::blank("Shaders");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        let mut other = Node::new(Kind::ShaderWrapper);
        other.props.shader_mut().preset = "GRITTY_GRADIENT".into();
        other.children.push(Node::new(Kind::Text));
        let mut no_file = Node::new(Kind::ShaderFill);
        no_file.props.shader_mut().custom = true;
        no_file.props.shader_mut().asset = String::new();
        let mut sized = Node::new(Kind::ShaderFill);
        sized.props.width = 50.0;
        sized.props.spec.insert("width_unit".into(), "%".into());
        sized.props.bindings.insert("height".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value" })).unwrap());
        sized.props.shader_mut().animation_mode = AnimationMode::Implicit;
        sized.props.shader_mut().time = 7.125;
        let mut tap = Node::new(Kind::ShaderWrapper);
        crate::render::shaders::set_preset(tap.props.shader_mut(), "TAPPABLE_BURN");
        tap.props.shader_mut().animation_mode = AnimationMode::Explicit;
        tap.props.shader_mut().range_end = Some(0.825);
        tap.props.shader_mut().tap.range_start = Some(0.2);
        p.pages[0].root.children.extend([other, no_file, sized, tap]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("RippleShaderWrap(") && code.matches("GrittyGradientShaderFill(").count() == 1, "{code}");
        assert!(code.contains("Container(\n") && code.contains("child:\n") && code.contains("return Container(\n"), "{code}");
        assert!(code.contains("width: MediaQuery.sizeOf(context).width * 0.50,\n") && code.contains("height: (value).toDouble(),\n") && code.contains("time: 7.125,"), "{code}");
        assert!(code.contains("rangeEnd: 0.825)") && code.contains("rangeStart: 0.2)"), "{code}");
    }
}
