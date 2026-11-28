use crate::core::model::ColorRef;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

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

pub fn presets_for(fill: bool) -> impl Iterator<Item = &'static Preset> {
    PRESETS.iter().filter(move |p| p.fill == fill)
}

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

    pub fn dart(self) -> &'static str {
        match self {
            AnimationMode::Implicit => "ShaderAnimationMode.implicit",
            AnimationMode::Continuous => "ShaderAnimationMode.continuous",
            AnimationMode::Explicit => "ShaderAnimationMode.explicit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaderSettings {
    pub preset: String,
    pub animation_mode: AnimationMode,
    pub time: f32,
    pub curve: Option<String>,
    pub duration_ms: Option<f32>,
    pub delay_ms: Option<f32>,
    pub looping: bool,
    pub reverse: bool,
    pub invert: bool,
    pub range_start: Option<f32>,
    pub range_end: Option<f32>,
    pub cache: Option<bool>,
    pub interactive: Option<bool>,
    pub persist_taps: Option<bool>,
    pub tap: TapAnimation,
    pub custom: bool,
    pub asset: String,
    pub uniforms: Vec<f32>,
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

pub fn fill_defaults() -> ShaderSettings {
    let mut s = ShaderSettings { cache: Some(true), ..ShaderSettings::default() };
    set_preset(&mut s, "GRITTY_GRADIENT");
    s
}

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

pub fn default_params(preset: &str) -> (Vec<(String, f64)>, Vec<(String, ColorRef)>) {
    params(preset).map(|p| (p.values.clone(), p.colors.iter().map(|(k, c)| (k.clone(), argb(c))).collect())).unwrap_or_default()
}

pub fn set_preset(s: &mut ShaderSettings, preset: &str) {
    s.preset = preset.to_string();
    let (values, colors) = default_params(preset);
    s.values = values;
    s.colors = colors;
}

pub fn dart_double(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{v:.1}") } else { format!("{v}") }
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
        assert_eq!(params("RIPPLE").unwrap().ranges["frequency"], ("Frequency".to_string(), 0.5, 5.0));
        let fill = fill_defaults();
        assert_eq!(fill.values.iter().find(|(k, _)| k == "gradientAngle").map(|v| v.1), Some(110.41));
        assert_eq!(fill.colors.len(), 10);
        assert!(PRESETS.iter().all(|p| params(p.id).is_some()));
    }
}
