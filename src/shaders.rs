//! Shader Wrapper and Shader Fill: the material_palette effects FlutterFlow puts over a child or
//! across an area. The preset table comes from the original's FFShaderPresetType enum (labels
//! beside each value in the object pool) and its ShaderPresetCodegenInfo records (class, shader
//! file, category, tap and background support). See MECHANICS.md, "Shader Wrapper and Shader Fill".

use crate::model::ColorRef;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// One preset: enum name, label in the editor, material_palette class, `.frag` file, whether it
/// fills an area (otherwise it wraps a child), whether it reacts to taps (ShaderPresetCodegenInfo
/// off_20 == 3) and whether it takes a background colour (off_30 == 3).
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub class: &'static str,
    pub frag: &'static str,
    pub fill: bool,
    pub taps: bool,
    pub background: bool,
}

const fn p(id: &'static str, label: &'static str, class: &'static str, frag: &'static str, fill: bool, taps: bool, background: bool) -> Preset {
    Preset { id, label, class, frag, fill, taps, background }
}

/// The 38 presets, in the enum's order.
pub const PRESETS: &[Preset] = &[
    p("RIPPLE", "Ripple", "RippleShaderWrap", "ripple.frag", false, false, true),
    p("CLICKABLE_RIPPLE", "Clickable Ripple", "ClickableRippleShaderWrap", "click_ripple.frag", false, true, true),
    p("GRITTY_GRADIENT", "Gritty Gradient", "GrittyGradientShaderFill", "gritty_gradient.frag", true, false, false),
    p("PERLIN_GRADIENT", "Perlin Gradient", "PerlinGradientShaderFill", "perlin_gradient.frag", true, false, false),
    p("SIMPLEX_GRADIENT", "Simplex Gradient", "SimplexGradientShaderFill", "simplex_gradient.frag", true, false, false),
    p("FBM_GRADIENT", "FBM Gradient", "FbmGradientShaderFill", "fbm_gradient.frag", true, false, false),
    p("TURBULENCE_GRADIENT", "Turbulence Gradient", "TurbulenceGradientShaderFill", "turbulence_gradient.frag", true, false, false),
    p("VORONOI_GRADIENT", "Voronoi Gradient", "VoronoiGradientShaderFill", "voronoi_gradient.frag", true, false, false),
    p("VORONOISE_GRADIENT", "Voronoise Gradient", "VoronoiseGradientShaderFill", "voronoise_gradient.frag", true, false, false),
    p("RADIAL_GRITTY_GRADIENT", "Radial Gritty Gradient", "RadialGrittyGradientShaderFill", "radial_gritty_gradient.frag", true, false, false),
    p("RADIAL_PERLIN_GRADIENT", "Radial Perlin Gradient", "RadialPerlinGradientShaderFill", "radial_perlin_gradient.frag", true, false, false),
    p("RADIAL_SIMPLEX_GRADIENT", "Radial Simplex Gradient", "RadialSimplexGradientShaderFill", "radial_simplex_gradient.frag", true, false, false),
    p("RADIAL_FBM_GRADIENT", "Radial FBM Gradient", "RadialFbmGradientShaderFill", "radial_fbm_gradient.frag", true, false, false),
    p("RADIAL_TURBULENCE_GRADIENT", "Radial Turbulence Gradient", "RadialTurbulenceGradientShaderFill", "radial_turbulence_gradient.frag", true, false, false),
    p("RADIAL_VORONOI_GRADIENT", "Radial Voronoi Gradient", "RadialVoronoiGradientShaderFill", "radial_voronoi_gradient.frag", true, false, false),
    p("RADIAL_VORONOISE_GRADIENT", "Radial Voronoise Gradient", "RadialVoronoiseGradientShaderFill", "radial_voronoise_gradient.frag", true, false, false),
    p("MARBLE_SMEAR", "Marble Smear", "MarbleSmearShaderFill", "marble_smear.frag", true, false, false),
    p("BURN", "Burn", "BurnShaderWrap", "burn.frag", false, false, false),
    p("RADIAL_BURN", "Radial Burn", "RadialBurnShaderWrap", "radial_burn.frag", false, false, false),
    p("TAPPABLE_BURN", "Tappable Burn", "TappableBurnShaderWrap", "tappable_burn.frag", false, true, false),
    p("SMOKE", "Smoke", "SmokeShaderWrap", "smoke.frag", false, false, false),
    p("RADIAL_SMOKE", "Radial Smoke", "RadialSmokeShaderWrap", "radial_smoke.frag", false, false, false),
    p("TAPPABLE_SMOKE", "Tappable Smoke", "TappableSmokeShaderWrap", "tappable_smoke.frag", false, true, false),
    p("PIXEL_DISSOLVE", "Pixel Dissolve", "PixelDissolveShaderWrap", "pixel_dissolve.frag", false, false, false),
    p("RADIAL_PIXEL_DISSOLVE", "Radial Pixel Dissolve", "RadialPixelDissolveShaderWrap", "radial_pixel_dissolve.frag", false, false, false),
    p("TAPPABLE_PIXEL_DISSOLVE", "Tappable Pixel Dissolve", "TappablePixelDissolveShaderWrap", "tappable_pixel_dissolve.frag", false, true, false),
    p("TAPPABLE_SLURP", "Tappable Slurp", "TappableSlurpShaderWrap", "tappable_slurp.frag", false, true, false),
    p("FUR_PLANAR", "Fur", "FurPlanarShaderFill", "fur_planar.frag", true, true, true),
    p("FUR_PLANAR_MASK", "Fur Mask", "FurPlanarMaskShaderWrap", "fur_planar_mask.frag", false, true, false),
    p("IRIDESCENT_LIQUID", "Iridescent Liquid", "IridescentLiquidShaderWrap", "iridescent_liquid_wrap.frag", false, false, false),
    p("IRIDESCENT_LIQUID_FILL", "Iridescent Liquid", "IridescentLiquidShaderFill", "iridescent_liquid.frag", true, false, false),
    p("LIQUID_PATINA", "Liquid Patina", "LiquidPatinaShaderFill", "liquid_patina.frag", true, false, false),
    p("METAL_SMOKE", "Metal Smoke", "MetalSmokeShaderFill", "metal_smoke.frag", true, false, false),
    p("KUWAHARA", "Kuwahara", "KuwaharaShaderWrap", "kuwahara.frag", false, false, false),
    p("CREPUSCULAR_RAYS", "Crepuscular Rays", "CrepuscularRaysShaderWrap", "crepuscular_rays.frag", false, false, false),
    p("DITHER", "Dither", "DitherShaderWrap", "dither_wrap.frag", false, false, false),
    p("PEEL", "Peel", "PeelShaderWrap", "peel_wrap.frag", false, false, false),
    p("TURBULENCE_WRAP", "Turbulence", "TurbulenceShaderWrap", "turbulence_wrap.frag", false, false, false),
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The presets a Shader Fill (`fill`) or a Shader Wrapper offers.
pub fn presets_for(fill: bool) -> impl Iterator<Item = &'static Preset> {
    PRESETS.iter().filter(move |p| p.fill == fill)
}

/// "Time Animation Behavior" (FFShaderAnimationMode).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimationMode {
    Implicit,
    #[default]
    Continuous,
    Explicit,
}

impl AnimationMode {
    pub const ALL: [AnimationMode; 3] = [AnimationMode::Implicit, AnimationMode::Continuous, AnimationMode::Explicit];

    pub fn label(self) -> &'static str {
        match self {
            AnimationMode::Implicit => "Implicit",
            AnimationMode::Continuous => "Continuous",
            AnimationMode::Explicit => "Explicit",
        }
    }

    /// generateShaderAnimModeProp (0x470f4c).
    pub fn dart(self) -> &'static str {
        match self {
            AnimationMode::Implicit => "ShaderAnimationMode.implicit",
            AnimationMode::Continuous => "ShaderAnimationMode.continuous",
            AnimationMode::Explicit => "ShaderAnimationMode.explicit",
        }
    }
}

/// FFShaderProperties as the rebuild keeps it. The defaults are the wrapper's
/// (FFShaderWrapperClass.defaultProto 0xedfdfc: preset mode, Ripple, Continuous, asset source).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaderSettings {
    /// FFShaderPresetType without its FF_SHADER_PRESET_ prefix.
    pub preset: String,
    pub animation_mode: AnimationMode,
    /// "Time" (Implicit).
    pub time: f32,
    /// Explicit: "Animation Curve", "Duration (ms)", "Delay (ms)", "Loop", "Reverse", "Invert",
    /// "Range Start", "Range End".
    pub curve: Option<String>,
    pub duration_ms: Option<f32>,
    pub delay_ms: Option<f32>,
    pub looping: bool,
    pub reverse: bool,
    pub invert: bool,
    pub range_start: Option<f32>,
    pub range_end: Option<f32>,
    /// "Cache"; the fill sets it on (0xedfbdc), the wrapper leaves it unset.
    pub cache: Option<bool>,
    /// "Interactive" and "Persist Taps", for the presets that react to taps.
    pub interactive: Option<bool>,
    pub persist_taps: Option<bool>,
    /// "Tap Animation" (buildTapAnimationEditors 0xc9da9c): every field starts unset.
    pub tap: TapAnimation,
    /// "Shader Mode" = "Shader Asset": the project's .frag file and its float uniforms
    /// (customUniformValues, "Uniform <n>").
    pub custom: bool,
    pub asset: String,
    pub uniforms: Vec<f32>,
    /// The preset's parameters (FFShaderParam rows): numbers, then colours, in the definition's
    /// order (buildDefaultShaderParams 0xca3b2c).
    pub values: Vec<(String, f64)>,
    pub colors: Vec<(String, ColorRef)>,
}

impl Default for ShaderSettings {
    fn default() -> Self {
        let (values, colors) = default_params("RIPPLE");
        ShaderSettings {
            values,
            colors,
            preset: "RIPPLE".into(),
            animation_mode: AnimationMode::Continuous,
            time: 0.0,
            curve: None,
            duration_ms: None,
            delay_ms: None,
            looping: false,
            reverse: false,
            invert: false,
            range_start: None,
            range_end: None,
            cache: None,
            interactive: None,
            persist_taps: None,
            tap: TapAnimation::default(),
            custom: false,
            asset: String::new(),
            uniforms: Vec::new(),
        }
    }
}

/// The tap presets' "Tap Animation" (FFShaderProperties tap* fields).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TapAnimation {
    pub curve: Option<String>,
    pub duration_ms: Option<f32>,
    pub delay_ms: Option<f32>,
    pub reverse: Option<bool>,
    pub invert: Option<bool>,
    pub range_start: Option<f32>,
    pub range_end: Option<f32>,
}

/// generateShaderTapConfigProp (0x471d68): only the fields that are set, nothing when none is.
pub fn tap_config_line(t: &TapAnimation) -> Option<String> {
    let ms = |v: f32| format!("Duration(milliseconds: ({}).round())", dart_double(v as f64));
    let mut parts = Vec::new();
    if let Some(v) = t.duration_ms { parts.push(format!("duration: {}", ms(v))); }
    if let Some(c) = &t.curve { parts.push(format!("curve: Curves.{}", crate::actions::curve_name(c))); }
    if let Some(v) = t.delay_ms { parts.push(format!("delay: {}", ms(v))); }
    if let Some(v) = t.reverse { parts.push(format!("reverse: {v}")); }
    if let Some(v) = t.invert { parts.push(format!("invert: {v}")); }
    if let Some(v) = t.range_start { parts.push(format!("rangeStart: {}", dart_double(v as f64))); }
    if let Some(v) = t.range_end { parts.push(format!("rangeEnd: {}", dart_double(v as f64))); }
    (!parts.is_empty()).then(|| format!("tapConfig: ShaderAnimationConfig({}),", parts.join(", ")))
}

/// generateCustomUniformsCode (0x47034c): one line per uniform; the wrapper chains them onto
/// `uniforms` (0x4704ec), the fill sets them by index (0x470468).
pub fn custom_uniform_lines(s: &ShaderSettings, fill: bool) -> Vec<String> {
    s.uniforms.iter().map(|v| {
        let v = dart_double(*v as f64);
        if fill { format!("shader.setFloat(idx++, {v});") } else { format!("..setFloat({v})") }
    }).collect()
}

/// The properties a custom shader gets (0x473f74 / 0x46ffd8): no preset parameters, no taps.
pub fn custom_property_lines(s: &ShaderSettings, color: &dyn Fn(&ColorRef) -> String, running: Option<&str>) -> Vec<String> {
    let plain = ShaderSettings { values: Vec::new(), colors: Vec::new(), ..s.clone() };
    property_lines(&plain, &PRESETS[2], color, running)
}

/// FFShaderFillClass.defaultProto (0xedfbdc): Gritty Gradient, Continuous, cache on.
pub fn fill_defaults() -> ShaderSettings {
    let mut s = ShaderSettings { cache: Some(true), ..ShaderSettings::default() };
    set_preset(&mut s, "GRITTY_GRADIENT");
    s
}

/// One preset's parameters as material_palette defines them: default numbers and colours
/// (ARGB hex), slider ranges (label, min, max) and descriptions.
#[derive(Deserialize)]
pub struct PresetParams {
    pub values: Vec<(String, f64)>,
    pub colors: Vec<(String, String)>,
    pub ranges: BTreeMap<String, (String, f64, f64)>,
    pub descriptions: BTreeMap<String, String>,
}

pub fn params(preset: &str) -> Option<&'static PresetParams> {
    static TABLE: OnceLock<BTreeMap<String, PresetParams>> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("shader_params.json")).unwrap_or_default()).get(preset)
}

fn argb(hex: &str) -> ColorRef {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0xFF000000);
    ColorRef::Custom([(v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8])
}

/// buildDefaultShaderParams (0xca3b2c): every default number, then every default colour.
pub fn default_params(preset: &str) -> (Vec<(String, f64)>, Vec<(String, ColorRef)>) {
    params(preset).map(|p| (p.values.clone(), p.colors.iter().map(|(k, c)| (k.clone(), argb(c))).collect())).unwrap_or_default()
}

/// Choosing another preset starts from its default parameters.
pub fn set_preset(s: &mut ShaderSettings, preset: &str) {
    s.preset = preset.to_string();
    let (values, colors) = default_params(preset);
    s.values = values;
    s.colors = colors;
}

/// A Dart double literal as `toString()` writes it (`5.0`, `0.65`).
pub fn dart_double(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{v:.1}") } else { format!("{v}") }
}

/// generateShaderParamsCode (0x472a30): `'<name>': <value>` for the numbers and the colours,
/// joined with ", ", in `params: ShaderParams(values: {…}, colors: {…}),`; nothing when empty.
pub fn params_line(s: &ShaderSettings, color: &dyn Fn(&ColorRef) -> String) -> Option<String> {
    let values: Vec<String> = s.values.iter().map(|(k, v)| format!("'{k}': {}", dart_double(*v))).collect();
    let colors: Vec<String> = s.colors.iter().map(|(k, c)| format!("'{k}': {}", color(c))).collect();
    let mut parts = Vec::new();
    if !values.is_empty() {
        parts.push(format!("values: {{{}}}", values.join(", ")));
    }
    if !colors.is_empty() {
        parts.push(format!("colors: {{{}}}", colors.join(", ")));
    }
    (!parts.is_empty()).then(|| format!("params: ShaderParams({}),", parts.join(", ")))
}

/// generateAllShaderPropertyCode (0x471ae0): the parameters, animation mode, explicit config,
/// time, cache, then the tap settings.
pub fn property_lines(s: &ShaderSettings, preset: &Preset, color: &dyn Fn(&ColorRef) -> String, running: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = params_line(s, color).into_iter().collect();
    // generateShaderAnimModeProp (0x470f4c): with a Shader Animation action, the mode only runs
    // while the shader's flag is on.
    match running {
        Some(flag) => out.push(format!("animationMode: {flag} ? {} : ShaderAnimationMode.implicit,", s.animation_mode.dart())),
        None => out.push(format!("animationMode: {},", s.animation_mode.dart())),
    }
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
            parts.push(format!("rangeStart: {v:.2}"));
        }
        if let Some(v) = s.range_end {
            parts.push(format!("rangeEnd: {v:.2}"));
        }
        out.push(format!("animationConfig: ShaderAnimationConfig({}),", parts.join(", ")));
    }
    // generateShaderTimeProp (0x4705fc).
    if s.animation_mode == AnimationMode::Implicit {
        out.push(format!("time: {:.2},", s.time));
    }
    // generateShaderCacheProp (0x47056c): only when set.
    if let Some(cache) = s.cache {
        out.push(format!("cache: {cache},"));
    }
    // generateShaderInteractiveProp / generateShaderPersistTapsProp (0x4729a0 / 0x472910).
    if preset.taps {
        if let Some(v) = s.interactive {
            out.push(format!("interactive: {v},"));
        }
        if let Some(v) = s.persist_taps {
            out.push(format!("persistTaps: {v},"));
        }
        out.extend(tap_config_line(&s.tap));
    }
    out
}

/// _shaderDimensionsCode (0x471434): a fixed size, or the space the parent gives (200.0 when
/// unbounded), read inside a LayoutBuilder.
pub fn fill_dimension(fixed: Option<f32>, width: bool) -> String {
    match fixed {
        Some(v) => format!("{v:.1}"),
        None if width => "constraints.maxWidth.isFinite ? constraints.maxWidth : 200.0".into(),
        None => "constraints.maxHeight.isFinite ? constraints.maxHeight : 200.0".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_follow_the_original_table() {
        assert_eq!(PRESETS.len(), 38);
        assert_eq!(presets_for(true).count(), 19);
        assert_eq!(presets_for(false).count(), 19);
        let ripple = preset("RIPPLE").unwrap();
        assert_eq!((ripple.class, ripple.frag, ripple.background, ripple.taps), ("RippleShaderWrap", "ripple.frag", true, false));
        assert_eq!(preset(&fill_defaults().preset).unwrap().class, "GrittyGradientShaderFill");
        assert!(preset("TAPPABLE_BURN").unwrap().taps);
        let mut s = ShaderSettings::default();
        let hex = |c: &ColorRef| match c { ColorRef::Custom([r, g, b, a]) => format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})"), _ => String::new() };
        // buildDefaultShaderParams 0xca3b2c / generateShaderParamsCode 0x472a30.
        let lines = property_lines(&s, ripple, &hex, None);
        assert!(lines[0].starts_with("params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, "), "{}", lines[0]);
        assert!(lines[0].ends_with("colors: {'bgColor': Color(0xFF202329)}),"));
        assert_eq!(lines[1], "animationMode: ShaderAnimationMode.continuous,");
        assert_eq!(params("RIPPLE").unwrap().ranges["frequency"], ("Frequency".to_string(), 0.5, 5.0));
        let fill = fill_defaults();
        assert_eq!(fill.values.iter().find(|(k, _)| k == "gradientAngle").map(|v| v.1), Some(110.41));
        assert_eq!(fill.colors.len(), 10);
        assert!(PRESETS.iter().all(|p| params(p.id).is_some()));
        s.values.clear();
        s.colors.clear();
        assert_eq!(property_lines(&s, ripple, &hex, None), ["animationMode: ShaderAnimationMode.continuous,"]);
        s.animation_mode = AnimationMode::Explicit;
        s.looping = true;
        assert_eq!(property_lines(&s, ripple, &hex, None)[1], "animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (2000.0).round()), delay: Duration(milliseconds: (0.0).round()), loop: true),");
        assert_eq!(fill_dimension(None, true), "constraints.maxWidth.isFinite ? constraints.maxWidth : 200.0");
        // generateShaderTapConfigProp 0x471d68: nothing until a tap field is set, and only for tap presets.
        let tappable = preset("TAPPABLE_BURN").unwrap();
        let mut t = ShaderSettings { values: vec![], colors: vec![], ..ShaderSettings::default() };
        assert!(!property_lines(&t, tappable, &hex, None).iter().any(|l| l.starts_with("tapConfig")));
        t.tap.duration_ms = Some(800.0);
        t.tap.invert = Some(true);
        let lines = property_lines(&t, tappable, &hex, None);
        assert_eq!(lines.last().unwrap(), "tapConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (800.0).round()), invert: true),");
        assert!(!property_lines(&t, ripple, &hex, None).iter().any(|l| l.starts_with("tapConfig")));
    }
}
