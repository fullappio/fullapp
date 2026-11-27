//! ShaderWrapper and ShaderFill in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): the material_palette effects
//! FlutterFlow puts over a child (`<Preset>ShaderWrap`) or across an area (`<Preset>ShaderFill` in a LayoutBuilder for its
//! size), or a custom shader from a project .frag file (ShaderWrap / ShaderFill with its float uniforms). The preset table,
//! the settings and their defaults stay in crate::shaders (the canvas reads them too); the package (material_palette,
//! `WidgetSpec::packages`), the `shaders:` list of pubspec.yaml (`codegen::pubspec`) and the custom shader files
//! (`media::sources`) stay where they were; the import is `IMPORT`, written by `page_file` / `component_file` when the tree
//! has a shader (`uses_shaders`). The Shader Animation action (start, stop, reset: the shader's running flag in
//! `_shaderAnimRunning`) stays in actions.rs and variable_sources.rs.
//!
//! A preset unknown or of the other kind (the panel shows "Unset"), or Shader Asset without a file, draws nothing: a
//! Container (around the wrapper's child, as the original, 0x47421c; the fill's area). A ShaderFill's size is a fixed
//! one, a share of the screen or its variable (its panel has Width and Height first, 0xc9bec0), else the parent's
//! constraints. The numbers are written with their shortest digits (Time 7.125, a range 0.2). No value has a ⚙.

use super::panel::{Editor, PanelCtx, Row};
use super::{choice_from, choice_value, color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, esc, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, WidgetProps};
use crate::shaders::{dart_double, default_params, preset, presets_for, AnimationMode, Preset, ShaderSettings, TapAnimation, PRESETS};
use egui::Ui;
use serde_json::{json, Value};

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
    // Implicit Animated, its Curve and Duration (the panel's, 44-shaderwrapper/06).
    stored: &["spec.implicit", "spec.implicit_curve", "spec.implicit_ms"],
    description: "A material_palette effect drawn over its one child (<Preset>ShaderWrap: Ripple, Burn, Smoke, Pixel Dissolve…, the tap \
        presets react to taps), or a custom fragment shader of the project (shaderMode asset: ShaderWrap with its uniforms); \
        without a child it wraps an empty Container. Its parameters, animation (continuous, implicit time or an explicit \
        curve), cache and tap settings.",
    props: &WRAPPER_PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e2e0}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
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
    // Implicit Animated, its Curve and Duration (the panel's, 44-shaderwrapper/06).
    stored: &["spec.implicit", "spec.implicit_curve", "spec.implicit_ms"],
    description: "A material_palette effect filling its area (<Preset>ShaderFill in a LayoutBuilder: gradients, Marble Smear, Fur, Liquid \
        Patina, Metal Smoke…), or a custom fragment shader of the project (shaderMode asset: ShaderFill with its uniforms). Its \
        size is the widget's stored width / height (200 × 200 when new): a fixed one (a number, a share of the screen or its \
        variable), else the space the parent gives (200 when unbounded). Its parameters, animation, cache (on when new) and tap settings.",
    props: &FILL_PROPS,
    rules: super::no_rules,
    panel: &FILL_PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e653}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_shader_fill_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFShaderFillClass.defaultProto (0xedfbdc): 200 x 200, Gritty Gradient, cache on.
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    *p.shader_mut() = crate::shaders::fill_defaults();
}

/// The import of both (ShaderWrapperCodeGen.requiredImportsInternal 0x40a0dc).
pub const IMPORT: &str = "package:material_palette/material_palette.dart";

/// Whether the tree has a ShaderWrapper or a ShaderFill (its file imports `IMPORT`).
/// The material_palette shaders the project's presets load, declared again in the app's pubspec as
/// `packages/material_palette/shaders/<file>`. material_palette (1.6.0, the latest) declares them under `lib/shaders/`
/// but loads them from `packages/material_palette/shaders/` (shader_definitions.dart): the asset wasn't there and every
/// preset stopped with "failed to fetch … 404" on the web (FragmentProgram.fromAsset fails the same way elsewhere).
/// Flutter takes a dependency's `lib/` file under that name when the app names it so.
pub fn package_shaders(project: &crate::model::Project) -> Vec<String> {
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

/// "Shader Mode": its label and name.
const MODES: &[(&str, &str)] = &[("Preset", "preset"), ("Shader Asset", "asset")];
/// "Time Animation Behavior" (FFShaderAnimationMode): ShaderAnimationMode's names.
const ANIMATION_MODES: &[(&str, &str)] = &[("Implicit", "implicit"), ("Continuous", "continuous"), ("Explicit", "explicit")];
/// The curves of Animation Curve / Tap Animation's Curve (actions::CURVE_CHOICES, "Unset" being null): label, Flutter's
/// Curves name.
const CURVES: &[(&str, &str)] = &[("Ease In", "easeIn"), ("Ease Out", "easeOut"), ("Ease In Out", "easeInOut"), ("Ease In Out Quint", "easeInOutQuint"),
    ("Linear", "linear"), ("Bounce Out", "bounceOut"), ("Elastic Out", "elasticOut")];

/// A preset as the agent writes it: one of the 38 presets' names, or "" (Unset). The panel offers the kind's own; a preset
/// of the other kind, as an unknown one, is exported as the kind's first (stored projects may hold one). Another preset
/// starts from its default parameters, as in the panel.
fn set_preset(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    let name: String = from("preset", v)?;
    if !name.is_empty() && preset(&name).is_none() {
        return Err(format!("\"preset\": {name:?} isn't a shader preset"));
    }
    if p.shader().preset != name {
        crate::shaders::set_preset(p.shader_mut(), &name);
    }
    Ok(())
}

/// The preset's numbers as the agent reads them: null while they are its defaults, else `[[name, value], …]` in their
/// order (the order they are exported in).
fn params_value(s: &ShaderSettings) -> Value {
    if s.values == default_params(&s.preset).0 {
        return Value::Null;
    }
    json!(s.values.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
}

/// The numbers from null (the preset's defaults), `[[name, value], …]` (all of them, in order), or `{name: value}` (those
/// named changed, a new one added after the others).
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

/// The preset's colours as the agent reads them: null while they are its defaults, else `[[name, colour], …]` in order.
fn colors_value(s: &ShaderSettings) -> Value {
    if s.colors == default_params(&s.preset).1 {
        return Value::Null;
    }
    json!(s.colors.iter().map(|(k, c)| json!([k, color_value(c)])).collect::<Vec<_>>())
}

/// The colours as `set_params` takes the numbers.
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

/// The Shader Wrapper / Shader Fill section (44-shaderwrapper, 45-shaderfill; FFShaderWrapperClass /
/// FFShaderFillClass.internalPropertyEditors 0xcb36a4 / 0xc9bec0): the fill's Width and Height first (each the
/// panel's width, PX | % on its label's line); Shader Mode (Custom, Preset); Shader Asset and its uniforms, or Preset
/// and its parameters (sliders and their values, the colours in lower case, each with ⚙); Implicit Animated (Curve,
/// Duration (ms) ⚙ once on); Interactive; Time Animation Behavior and its rows; Persist Taps and Tap Animation; Cache.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static FILL_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The order the panel lists a preset's parameters in: Ripple's colour then its origins first (its Origin Scale has
/// no row, 44-shaderwrapper/02); a gradient's colours, as many as its Color Count, just before Color Count
/// (45-shaderfill/03); the colours first otherwise. (false, i): values[i]; (true, i): colors[i].
fn param_order(s: &ShaderSettings) -> Vec<(bool, usize)> {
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

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    use crate::model::VarType;
    use egui::Id;
    let (k, id, theme) = (ctx.kind, ctx.id, ctx.theme);
    let fill = k == Kind::ShaderFill;
    let mut f = ff::Form::begin(ui);
    if fill {
        // Width and Height, each across the panel (45-shaderfill/02).
        for (c, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let cap = f.line_of(20.0, ff::FIELD);
            let bind = crate::bindings::field(k, label);
            ff::label_var(ui, f.x, cap, label, None, id, ctx.bindings, ctx.choices);
            let unit_key = format!("{key}_unit");
            let mut percent = ctx.props.spec.get(&unit_key).is_some_and(|u| u == "%");
            if ff::units(ui, Id::new(("shader-units", id, key)), f.x + f.w, cap, &mut percent) {
                if percent { ctx.props.spec.insert(unit_key.clone(), "%".into()); } else { ctx.props.spec.remove(&unit_key); }
            }
            let cell = egui::Rect::from_min_size(egui::pos2(f.x, cap + 20.0), egui::vec2(f.w, ff::FIELD));
            if let Some((bkey, ty)) = bind { if ff::bound_chip(ui, cell, bkey, ty, ctx.bindings) { continue; } }
            use crate::model::SizeMode;
            let p = &mut *ctx.props;
            let (mode, v) = if c == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let tip = if c == 0 { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" };
            if let Some(new) = ff::size_field(ui, cell, Id::new(("shader-size", id, key)), value, true, tip) {
                let (m, val) = match new { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if c == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
            }
        }
    }
    // Shader Mode: Custom (the project's .frag file) or Preset.
    let cap = f.line();
    ff::label(ui, f.x, cap, "Shader Mode", ff::MUTED);
    let modes = ["Custom", "Preset"];
    let custom = ctx.props.shader().custom;
    if let Some(i) = ff::dropdown(ui, Id::new(("shader-mode", id)), f.full(cap + 19.0), &modes, if custom { 0 } else { 1 }) { ctx.props.shader_mut().custom = i == 0; }
    if ctx.props.shader().custom {
        // The project's .frag file and buildCustomUniformEditors (0xca03e0): « Uniform <n> », 0 … 10.
        let cap = f.line();
        ff::label(ui, f.x, cap, "Shader Asset", ff::MUTED);
        let cell = f.full(cap + 19.0);
        let s = ctx.props.shader_mut();
        let name = std::path::Path::new(&s.asset).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Unset".into());
        let response = ui.interact(cell, Id::new(("shader-asset", id)), egui::Sense::click());
        ff::frame(ui, cell, ff::LIST_FILL, false);
        ui.painter().text(egui::pos2(cell.left() + 10.0, cell.center().y), egui::Align2::LEFT_CENTER, &name, ff::font(13.0), if s.asset.is_empty() { ff::MUTED } else { ff::TEXT });
        if response.on_hover_text(&s.asset).clicked() {
            if let Some(file) = crate::file_dialog::FileDialog::new().add_filter("Fragment shader", &["frag"]).pick_file() { s.asset = file.to_string_lossy().to_string(); }
        }
        let count = s.uniforms.len();
        for i in 0..count {
            let v = ctx.props.shader().uniforms[i] as f64;
            if let Some(v) = ff::slider_row(ui, &mut f, id, &format!("uniform{i}"), &format!("Uniform {}", i + 1), None, Some(v), 0.0..=10.0, ctx.bindings, ctx.choices) {
                ctx.props.shader_mut().uniforms[i] = v.unwrap_or(0.0) as f32;
            }
        }
        let top = f.custom(12.0, ff::FIELD, 10.0);
        let add = egui::Rect::from_min_size(egui::pos2(f.x, top), egui::vec2(120.0, ff::FIELD));
        let response = ui.interact(add, Id::new(("shader-add-uniform", id)), egui::Sense::click());
        ff::frame(ui, add, egui::Color32::TRANSPARENT, false);
        ui.painter().text(add.center(), egui::Align2::CENTER_CENTER, "+ Add Uniform", ff::font(13.0), ff::TEXT);
        if response.clicked() { ctx.props.shader_mut().uniforms.push(0.0); }
    } else {
        let cap = f.line();
        ff::label(ui, f.x, cap, "Preset", ff::MUTED);
        let options: Vec<&Preset> = presets_for(fill).collect();
        let names: Vec<&str> = options.iter().map(|p| p.label).collect();
        let current = options.iter().position(|o| o.id == ctx.props.shader().preset);
        let shown = if current.is_none() { Some("Unset") } else { None };
        if let Some(i) = ff::dropdown_shown(ui, Id::new(("shader-preset", id)), f.full(cap + 19.0), &names, current.unwrap_or(0), shown) {
            crate::shaders::set_preset(ctx.props.shader_mut(), options[i].id);
        }
        // The preset's parameters (FFShaderParam): a slider over the definition's range and its value, a colour.
        if let Some(defs) = crate::shaders::params(&ctx.props.shader().preset) {
            for (is_color, i) in param_order(ctx.props.shader()) {
                if is_color {
                    let key = defs.colors.get(i).map(|(k, _)| k.as_str()).unwrap_or("");
                    let cap = f.line();
                    let bind: Option<(&'static str, VarType)> = (!key.is_empty()).then_some((key, VarType::Color));
                    ff::label_var(ui, f.x, cap, key, bind, id, ctx.bindings, ctx.choices);
                    let cell = f.left(cap + 19.0);
                    if !key.is_empty() && ff::bound_chip(ui, cell, key, VarType::Color, ctx.bindings) { continue; }
                    let c = ctx.props.shader().colors[i].1.clone();
                    let default = crate::shaders::default_params(&ctx.props.shader().preset).1.get(i).map(|(_, c)| c.clone()).unwrap_or(ColorRef::None);
                    if let Some(c) = ff::color_cell(ui, cell, ("shader-color", id, i), &c, theme, default, true) { ctx.props.shader_mut().colors[i].1 = c; }
                } else {
                    let key = defs.values.get(i).map(|(k, _)| k.as_str()).unwrap_or("");
                    let value = ctx.props.shader().values[i].1;
                    let (label, range) = match defs.ranges.get(key) { Some((label, min, max)) => (label.as_str(), *min..=*max), None => (key, value.min(0.0)..=value.max(1.0)) };
                    let bind: Option<(&'static str, VarType)> = (!key.is_empty()).then_some((key, VarType::Double));
                    if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, bind, Some(value), range, ctx.bindings, ctx.choices) {
                        ctx.props.shader_mut().values[i].1 = v.unwrap_or(0.0);
                    }
                }
            }
        }
    }
    // Implicit Animated (44-shaderwrapper/06): Curve and Duration (ms) ⚙ once on.
    let on = ctx.props.spec.get("implicit").is_some_and(|v| v == "true");
    let cap_before = f.end;
    if let Some(v) = ff::bold_switch(ui, &mut f, Id::new(("shader-implicit", id)), "Implicit Animated", on, true) { ctx.props.spec.insert("implicit".into(), v.to_string()); }
    let _ = cap_before;
    if on {
        f.end -= 4.0;
        let cap = f.line();
        ff::label(ui, f.x, cap, "Curve", ff::MUTED);
        let curves = ["Linear", "Ease", "Ease In", "Ease Out", "Ease In Out", "Fast Out Slow In", "Bounce In", "Bounce Out", "Elastic In", "Elastic Out"];
        let current = ctx.props.spec.get("implicit_curve").cloned().unwrap_or_else(|| "Linear".into());
        let at = curves.iter().position(|c| *c == current).unwrap_or(0);
        if let Some(i) = ff::dropdown(ui, Id::new(("shader-implicit-curve", id)), f.full(cap + 19.0), &curves, at) { ctx.props.spec.insert("implicit_curve".into(), curves[i].into()); }
        let ms = ctx.props.spec.get("implicit_ms").and_then(|v| v.parse::<f64>().ok()).unwrap_or(500.0);
        if let Some(v) = ff::slider_row(ui, &mut f, id, "implicit_ms", "Duration (ms)", Some(("implicit_ms", VarType::Double)), Some(ms), 0.0..=5000.0, ctx.bindings, ctx.choices) {
            ctx.props.spec.insert("implicit_ms".into(), v.map(ff::decimal).unwrap_or_default());
        }
    }
    let s = ctx.props.shader_mut();
    let taps = !s.custom && preset(&s.preset).is_some_and(|p| p.taps);
    if taps {
        let cap = f.switch();
        ff::label(ui, f.x, cap, "Interactive", ff::MUTED);
        let mut v = s.interactive.unwrap_or(true);
        if ff::switch(ui, Id::new(("shader-interactive", id)), f.x + f.w, cap + 4.5, &mut v).changed() { s.interactive = Some(v); }
    }
    // Time Animation Behavior: Implicit, Continuous, Explicit.
    let cap = f.line();
    ff::label(ui, f.x, cap, "Time Animation Behavior", ff::MUTED);
    let labels: Vec<&str> = AnimationMode::ALL.iter().map(|m| m.label()).collect();
    let at = AnimationMode::ALL.iter().position(|m| *m == s.animation_mode).unwrap_or(1);
    if let Some(i) = ff::dropdown(ui, Id::new(("shader-anim", id)), f.full(cap + 19.0), &labels, at) { s.animation_mode = AnimationMode::ALL[i]; }
    match s.animation_mode {
        AnimationMode::Implicit => {
            let t = s.time as f64;
            if let Some(v) = ff::slider_row(ui, &mut f, id, "time", "Time", None, Some(t), 0.0..=10.0, ctx.bindings, ctx.choices) { ctx.props.shader_mut().time = v.unwrap_or(0.0) as f32; }
        }
        AnimationMode::Explicit => {
            let cap = f.line();
            ff::label(ui, f.x, cap, "Animation Curve", ff::MUTED);
            let curves = crate::actions::CURVE_CHOICES;
            let current = s.curve.clone().unwrap_or_else(|| "Unset".into());
            let at = curves.iter().position(|c| *c == current).unwrap_or(0);
            if let Some(i) = ff::dropdown(ui, Id::new(("shader-curve", id)), f.full(cap + 19.0), curves, at) { s.curve = (curves[i] != "Unset").then(|| curves[i].to_string()); }
            for (key, label, default, max) in [("duration", "Duration (ms)", 2000.0, 10000.0), ("delay", "Delay (ms)", 0.0, 5000.0)] {
                let v = if key == "duration" { ctx.props.shader().duration_ms } else { ctx.props.shader().delay_ms }.unwrap_or(default) as f64;
                if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, None, Some(v), 0.0..=max, ctx.bindings, ctx.choices) {
                    let s = ctx.props.shader_mut();
                    if key == "duration" { s.duration_ms = v.map(|v| v as f32); } else { s.delay_ms = v.map(|v| v as f32); }
                }
            }
            for (i, label) in ["Loop", "Reverse", "Invert"].into_iter().enumerate() {
                let cap = f.switch();
                ff::label(ui, f.x, cap, label, ff::MUTED);
                let s = ctx.props.shader_mut();
                let value = [&mut s.looping, &mut s.reverse, &mut s.invert];
                let v = value.into_iter().nth(i).unwrap();
                ff::switch(ui, Id::new(("shader-explicit", id, i)), f.x + f.w, cap + 4.5, v);
            }
            for (key, label, default) in [("range_start", "Range Start", 0.0), ("range_end", "Range End", 1.0)] {
                let v = if key == "range_start" { ctx.props.shader().range_start } else { ctx.props.shader().range_end }.unwrap_or(default) as f64;
                if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, None, Some(v), 0.0..=1.0, ctx.bindings, ctx.choices) {
                    let s = ctx.props.shader_mut();
                    if key == "range_start" { s.range_start = v.map(|v| v as f32); } else { s.range_end = v.map(|v| v as f32); }
                }
            }
        }
        AnimationMode::Continuous => {}
    }
    if taps {
        let cap = f.switch();
        ff::label(ui, f.x, cap, "Persist Taps", ff::MUTED);
        let s = ctx.props.shader_mut();
        let mut v = s.persist_taps.unwrap_or(false);
        if ff::switch(ui, Id::new(("shader-persist", id)), f.x + f.w, cap + 4.5, &mut v).changed() { s.persist_taps = Some(v); }
        // buildTapAnimationEditors (0xc9da9c): every row starts unset.
        let (_, _) = ff::sub_title(ui, &mut f, id, "Tap Animation", 19.0, false);
        let cap = f.line();
        ff::label(ui, f.x, cap, "Curve", ff::MUTED);
        let curves = crate::actions::CURVE_CHOICES;
        let tap = &mut ctx.props.shader_mut().tap;
        let current = tap.curve.clone().unwrap_or_else(|| "Unset".into());
        let at = curves.iter().position(|c| *c == current).unwrap_or(0);
        if let Some(i) = ff::dropdown(ui, Id::new(("shader-tap-curve", id)), f.full(cap + 19.0), curves, at) { tap.curve = (curves[i] != "Unset").then(|| curves[i].to_string()); }
        for (key, label, max) in [("tap_duration", "Duration (ms)", 10000.0), ("tap_delay", "Delay (ms)", 5000.0)] {
            let t = &ctx.props.shader().tap;
            let v = if key == "tap_duration" { t.duration_ms } else { t.delay_ms }.map(|v| v as f64);
            if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, None, v, 0.0..=max, ctx.bindings, ctx.choices) {
                let t = &mut ctx.props.shader_mut().tap;
                if key == "tap_duration" { t.duration_ms = v.map(|v| v as f32); } else { t.delay_ms = v.map(|v| v as f32); }
            }
        }
        for (i, label) in ["Reverse", "Invert"].into_iter().enumerate() {
            let cap = f.switch();
            ff::label(ui, f.x, cap, label, ff::MUTED);
            let t = &mut ctx.props.shader_mut().tap;
            let mut v = if i == 0 { t.reverse } else { t.invert }.unwrap_or(false);
            if ff::switch(ui, Id::new(("shader-tap-switch", id, i)), f.x + f.w, cap + 4.5, &mut v).changed() { if i == 0 { t.reverse = Some(v); } else { t.invert = Some(v); } }
        }
        for (key, label, default) in [("tap_range_start", "Range Start", 0.0), ("tap_range_end", "Range End", 1.0)] {
            let t = &ctx.props.shader().tap;
            let v = if key == "tap_range_start" { t.range_start } else { t.range_end }.unwrap_or(default) as f64;
            if let Some(v) = ff::slider_row(ui, &mut f, id, key, label, None, Some(v), 0.0..=1.0, ctx.bindings, ctx.choices) {
                let t = &mut ctx.props.shader_mut().tap;
                if key == "tap_range_start" { t.range_start = v.map(|v| v as f32); } else { t.range_end = v.map(|v| v as f32); }
            }
        }
    }
    // Cache: on for a new fill (0xedfbdc), off for a wrapper.
    let cap = f.switch();
    ff::label(ui, f.x, cap, "Cache", ff::MUTED);
    let s = ctx.props.shader_mut();
    let mut v = s.cache.unwrap_or(false);
    if ff::switch(ui, Id::new(("shader-cache", id)), f.x + f.w, cap + 4.5, &mut v).on_hover_text("Cache the shader output to improve performance").changed() { s.cache = Some(v); }
    f.finish(ui);
}

/// generateShaderTapConfigProp (0x471d68): `ShaderAnimationConfig(…)` with only the fields that are set, None when none is.
fn tap_config(t: &TapAnimation) -> Option<String> {
    let ms = |v: f32| format!("Duration(milliseconds: ({}).round())", short(v));
    let mut parts = Vec::new();
    if let Some(v) = t.duration_ms { parts.push(format!("duration: {}", ms(v))); }
    if let Some(c) = &t.curve { parts.push(format!("curve: Curves.{}", crate::actions::curve_name(c))); }
    if let Some(v) = t.delay_ms { parts.push(format!("delay: {}", ms(v))); }
    if let Some(v) = t.reverse { parts.push(format!("reverse: {v}")); }
    if let Some(v) = t.invert { parts.push(format!("invert: {v}")); }
    if let Some(v) = t.range_start { parts.push(format!("rangeStart: {}", short(v))); }
    if let Some(v) = t.range_end { parts.push(format!("rangeEnd: {}", short(v))); }
    (!parts.is_empty()).then(|| format!("ShaderAnimationConfig({})", parts.join(", ")))
}

/// generateCustomUniformsCode (0x47034c): one line per uniform; the wrapper chains them onto `uniforms` (0x4704ec), the
/// fill sets them by index (0x470468).
fn custom_uniform_lines(s: &ShaderSettings, fill: bool) -> Vec<String> {
    s.uniforms.iter().map(|v| {
        let v = dart_double(*v as f64);
        if fill { format!("shader.setFloat(idx++, {v});") } else { format!("..setFloat({v})") }
    }).collect()
}

/// generateShaderParamsCode (0x472a30): `ShaderParams(values: {…}, colors: {…})`, `'<name>': <value>` joined with ", ";
/// None when both are empty.
fn params(s: &ShaderSettings) -> Option<String> {
    // A parameter set from a variable (its ⚙, keyed by the parameter's name): the variable's value.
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

/// generateAllShaderPropertyCode (0x471ae0) as arguments of `c`: the parameters, animation mode, explicit config, time,
/// cache, then the tap settings (for a tap preset). `running` is the shader's flag when a Shader Animation action drives it.
fn properties(mut c: Call, s: &ShaderSettings, preset: &Preset, running: Option<&str>) -> Call {
    if let Some(params) = params(s) {
        c = c.arg("params", params);
    }
    // generateShaderAnimModeProp (0x470f4c): with a Shader Animation action, the mode only runs while the shader's flag
    // is on.
    c = match running {
        Some(flag) => c.arg("animationMode", format!("{flag} ? {} : ShaderAnimationMode.implicit", s.animation_mode.dart())),
        None => c.arg("animationMode", s.animation_mode.dart()),
    };
    // generateShaderAnimConfigProp (0x47073c): duration and delay fall back to 2000.0 and 0.0.
    if s.animation_mode == AnimationMode::Explicit {
        let mut parts = vec![format!("duration: Duration(milliseconds: ({:.1}).round())", s.duration_ms.unwrap_or(2000.0))];
        if let Some(curve) = &s.curve {
            parts.push(format!("curve: Curves.{}", crate::actions::curve_name(curve)));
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
    // generateShaderTimeProp (0x4705fc).
    if s.animation_mode == AnimationMode::Implicit {
        c = c.arg("time", short(s.time));
    }
    // generateShaderCacheProp (0x47056c): only when set.
    if let Some(cache) = s.cache {
        c = c.arg("cache", cache.to_string());
    }
    // generateShaderInteractiveProp / generateShaderPersistTapsProp (0x4729a0 / 0x472910).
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

/// The properties of a custom shader (0x473f74 / 0x46ffd8): no preset parameters, no taps.
fn custom_properties(c: Call, s: &ShaderSettings, running: Option<&str>) -> Call {
    let plain = ShaderSettings { values: Vec::new(), colors: Vec::new(), ..s.clone() };
    properties(c, &plain, &PRESETS[2], running)
}

/// _shaderDimensionsCode (0x471434): a fixed size (a number, a share of the screen, or its variable: Gen::dimension), or
/// the space the parent gives (200.0 when unbounded), read inside a LayoutBuilder.
fn fill_dimension(g: &Gen, p: &WidgetProps, width: bool) -> String {
    let (key, mode, value) = if width { ("width", p.width_mode, p.width) } else { ("height", p.height_mode, p.height) };
    match g.dimension(p, key, mode, value).filter(|d| d != "double.infinity") {
        Some(d) => d,
        None if width => "constraints.maxWidth.isFinite ? constraints.maxWidth : 200.0".into(),
        None => "constraints.maxHeight.isFinite ? constraints.maxHeight : 200.0".into(),
    }
}

/// A number of the settings (stored as f32) as Dart: its shortest digits (7.125, 0.2), not two decimals nor the f32's
/// noise (0.20000000298023224).
fn short(v: f32) -> String {
    dart_double(v.to_string().parse::<f64>().unwrap_or(v as f64))
}

thread_local! {
    /// The parameters of the shader being written that are set from variables: (name, Dart value).
    static BOUND: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// For a call written at `ind`. A wrapper: ShaderWrapperCodeGen._generatePresetCode (0x47421c), `<Class>(`, the settings
/// and `child:` then the child (`child: Container(),` when empty), or _generateCustomCode (0x473f74) for a custom shader
/// with its file: `ShaderWrap(shaderPath: …, uniformsCallback: …,` first. A fill: ShaderFillCodeGen._generatePresetCode
/// (0x47175c) / _generateCustomCode (0x46ffd8), `LayoutBuilder(`, `builder: (context, constraints) {`, `return <Class>(`
/// with its width and height (_shaderDimensionsCode 0x471434) and the settings, `);`, `},`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let s = p.shader();
    let bound: Vec<(String, String)> = s.values.iter().map(|(k, _)| k).chain(s.colors.iter().map(|(k, _)| k))
        .filter_map(|k| crate::bindings::dart_value(g.project, p, k).map(|v| (k.clone(), v))).collect();
    BOUND.with(|b| *b.borrow_mut() = bound);
    let running = crate::actions::shader_animation_targets(g.project).contains(&n.id.to_string()).then(|| format!("(_shaderAnimRunning['{}'] ?? false)", n.id));
    let custom = s.custom && !s.asset.trim().is_empty();
    let path = || format!("'{}'", esc(&crate::media::export_path(s.asset.trim())));
    // The preset drawn: the kind's own (a wrapper's, a fill's); another one or none (the panel shows "Unset"), or Shader
    // Asset without a file, draws nothing: a Container (0x47421c).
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
        // Nothing to draw: the area, empty.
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

/// material_palette's fill (`ShaderFill` › `CustomPaint(size: Size(width, height))`, shader_fill.dart:203-238): its
/// width and height, each the `LayoutBuilder`'s room when the panel's is unset or ∞ (200 when that is unbounded),
/// constrained.
struct ShaderFillBox {
    w: Option<f64>,
    h: Option<f64>,
}

impl crate::layout::prim::CustomBox for ShaderFillBox {
    fn name(&self) -> &'static str {
        "RenderCustomPaint"
    }
    fn dry_layout(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        let w = self.w.unwrap_or(if c.max_w.is_finite() { c.max_w } else { 200.0 });
        let h = self.h.unwrap_or(if c.max_h.is_finite() { c.max_h } else { 200.0 });
        c.constrain(crate::layout::Size::new(w, h))
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): a ShaderWrapper is its child's size
/// (`ShaderWrap` is a proxy, animated_sampler_repaint.dart:77; `Container(child)` without a preset; `Container()` without
/// a child); a ShaderFill is `LayoutBuilder › <preset>(width:, height:)` ([`ShaderFillBox`]), the shader reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::Prim, reserved, tree::Paint};
    let p = &n.props;
    if n.kind == Kind::ShaderWrapper {
        let child = reserved::one_or(cx, n.children.first(), |cx| compose::container(&mut cx.tree, Default::default()));
        return compose::proxy(&mut cx.tree, Paint::None, Some(child), "ShaderWrap");
    }
    let dim = |key: &str, mode, value| cx.dimension(p, key, mode, value).filter(|d| d.is_finite());
    let (w, h) = (dim("width", p.width_mode, p.width), dim("height", p.height_mode, p.height));
    let fill = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(ShaderFillBox { w, h })), None, "RenderCustomPaint");
    let fill = reserved::painted(cx, n, fill, 0);
    compose::proxy(&mut cx.tree, Paint::None, Some(fill), "LayoutBuilder")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Project;
    use crate::inspector::Fresh;

    /// The presets' shader files are declared where material_palette loads them from, once each.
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
        let pubspec = crate::codegen::pubspec(&p).text;
        assert!(pubspec.contains(&format!("  shaders:\n    - {}\n    - packages/material_palette/shaders/ripple.frag\n", crate::media::export_path("/tmp/glow.frag"))), "{pubspec}");
        assert_eq!(pubspec.matches("ripple.frag").count(), 1);
    }

    /// The settings' arguments as the generator writes them, one a line.
    fn lines(s: &ShaderSettings, preset: &Preset, running: Option<&str>) -> Vec<String> {
        let mut out = vec![];
        properties(Call::new("X"), s, preset, running).lines(0, &mut out);
        out[1..out.len() - 1].iter().map(|(_, l)| l.clone()).collect()
    }

    #[test]
    fn settings_export_like_the_original() {
        let ripple = preset("RIPPLE").unwrap();
        let mut s = ShaderSettings::default();
        // buildDefaultShaderParams 0xca3b2c / generateShaderParamsCode 0x472a30.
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
        // generateShaderTapConfigProp 0x471d68: nothing until a tap field is set, and only for tap presets.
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
            let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), spec.props.len());
            assert_eq!(props["preset"]["default"], json!(first));
            assert_eq!(props["preset"]["choices"].as_array().unwrap().len(), 19);
            assert_eq!((&props["params"]["default"], &props["colors"]["default"]), (&Value::Null, &Value::Null));
            assert_eq!((&props["shaderMode"]["default"], &props["animationMode"]["default"]), (&json!("preset"), &json!("continuous")));
            assert_eq!((&props["time"]["default"], &props["loop"]["default"], &props["tapCurve"]["default"]), (&json!(0.0), &json!(false), &Value::Null));
            assert!(props.values().all(|p| p.get("bindable").is_none()));
        }
        assert_eq!(crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ShaderWrapper).unwrap()["props"]["cache"]["default"], Value::Null);
        assert_eq!(crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ShaderFill).unwrap()["props"]["cache"]["default"], json!(true));
        // Every preset is offered by its kind.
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
        let set = |p: &mut Project, id: u64, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, wid, json!({ "preset": "TAPPABLE_BURN", "params": { "speed": 0.5 }, "colors": { "fireColor": "Primary" }, "animationMode": "explicit",
            "curve": "bounceOut", "duration": 1200, "loop": true, "rangeEnd": 0.75, "interactive": false, "persistTaps": true, "tapDuration": 800, "tapInvert": true,
            "cache": false })).unwrap();
        set(&mut p, fid, json!({ "shaderMode": "asset", "shaderPath": "/tmp/glow.frag", "uniforms": [1.5, 2], "animationMode": "implicit", "time": 2.5 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let shader = crate::media::export_path("/tmp/glow.frag");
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
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(wid).unwrap());
        assert_eq!((&view["props"]["preset"], &view["props"]["curve"], &view["props"]["tapInvert"]), (&json!("TAPPABLE_BURN"), &json!("bounceOut"), &json!(true)));
        assert_eq!(view["props"]["params"][3], json!(["speed", 0.5]));
        assert!(!view["props"].as_object().unwrap().contains_key("shader"), "{view}");
        // null: the preset's defaults again; another preset starts from its own.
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

    /// A preset unknown or of the other kind, or Shader Asset without a file, draws nothing (a Container, around the
    /// wrapper's child); a fill's size reads % and its variable; Time and the ranges keep their shortest digits.
    #[test]
    fn unset_presets_fill_sizes_and_numbers_export_as_shown() {
        let mut p = Project::blank("Shaders");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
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
        crate::shaders::set_preset(tap.props.shader_mut(), "TAPPABLE_BURN");
        tap.props.shader_mut().animation_mode = AnimationMode::Explicit;
        tap.props.shader_mut().range_end = Some(0.825);
        tap.props.shader_mut().tap.range_start = Some(0.2);
        p.pages[0].root.children.extend([other, no_file, sized, tap]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("RippleShaderWrap(") && code.matches("GrittyGradientShaderFill(").count() == 1, "{code}");
        assert!(code.contains("Container(\n") && code.contains("child:\n") && code.contains("return Container(\n"), "{code}");
        assert!(code.contains("width: MediaQuery.sizeOf(context).width * 0.50,\n") && code.contains("height: (value).toDouble(),\n") && code.contains("time: 7.125,"), "{code}");
        assert!(code.contains("rangeEnd: 0.825)") && code.contains("rangeStart: 0.2)"), "{code}");
    }
}
