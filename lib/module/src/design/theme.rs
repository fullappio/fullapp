//! Design theme: three fonts, colour tokens (light + dark), text styles, spacing, radii and
//! shadows, as the original's theme snapshot (theme.get(): fonts, colors, text_styles, spacing,
//! radii, radius_scale, shadows). The 15 preset themes are the original's own values, read
//! from it one by one (tools/theme_data.py, MECHANICS.md §17).

use ecolor::Color32;
use serde::{Deserialize, Serialize};

pub const COLOR_TOKENS: &[&str] = &[
    "primary",
    "on_primary",
    "primary_container",
    "on_primary_container",
    "secondary",
    "on_secondary",
    "secondary_container",
    "on_secondary_container",
    "accent",
    "on_accent",
    "accent_container",
    "on_accent_container",
    "background",
    "on_background",
    "secondary_background",
    "surface",
    "on_surface",
    "surface_variant",
    "on_surface_variant",
    "primary_text",
    "secondary_text",
    "hint",
    "outline",
    "divider",
    "success",
    "on_success",
    "warning",
    "on_warning",
    "error",
    "on_error",
    "info",
    "on_info",
    "transparent",
    "full_contrast",
];

pub const TEXT_STYLES: &[&str] = &[
    "display_large",
    "display_medium",
    "display_small",
    "headline_large",
    "headline_medium",
    "headline_small",
    "title_large",
    "title_medium",
    "title_small",
    "body_large",
    "body_medium",
    "body_small",
    "label_large",
    "label_medium",
    "label_small",
];

pub const SPACING: &[(&str, f32)] = &[
    ("none", 0.0),
    ("xs", 4.0),
    ("sm", 8.0),
    ("md", 16.0),
    ("lg", 24.0),
    ("xl", 32.0),
    ("xxl", 48.0),
    ("xxxl", 64.0),
];

/// The corner scale at the Corner Radius slider's base position (0.25, "Subtle"); the slider
/// multiplies it by 4 × its value (measured: 0.125 → 0, 1, 2, 4, 6, 8, 12; 0.5 → 0, 4, 8, 16,
/// 24, 32, 48; "full" stays 9999).
pub const RADII: &[(&str, f32)] = &[
    ("none", 0.0),
    ("xs", 2.0),
    ("sm", 4.0),
    ("md", 8.0),
    ("lg", 12.0),
    ("xl", 16.0),
    ("xxl", 24.0),
    ("full", 9999.0),
];

pub const SHADOWS: &[&str] = &["none", "xs", "sm", "md", "lg", "xl", "xxl"];

/// Which of the theme's three fonts a text style uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontRole {
    #[default]
    Primary,
    Secondary,
    Mono,
}

impl FontRole {
    pub const ALL: [FontRole; 3] = [FontRole::Primary, FontRole::Secondary, FontRole::Mono];
    pub fn label(self) -> &'static str {
        match self {
            FontRole::Primary => "primary",
            FontRole::Secondary => "secondary",
            FontRole::Mono => "mono",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    pub size: f32,
    pub weight: u16,
    pub height: f32,
    #[serde(default)]
    pub font: FontRole,
}

/// One shadow token as the original stores it: colour (#RRGGBBAA), offset, blur and spread.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShadowDef {
    pub color: String,
    pub dx: f32,
    pub dy: f32,
    pub blur: f32,
    pub spread: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub color: Color32,
    pub dx: f32,
    pub dy: f32,
    pub blur: f32,
    pub spread: f32,
}

/// Shadows of a theme saved before it carried its own (the original's MediConnect values).
fn default_shadow(name: &str) -> ShadowDef {
    let (dy, blur) = match name {
        "xs" => (1.0, 2.0),
        "sm" => (2.0, 4.0),
        "md" => (4.0, 12.0),
        "lg" => (8.0, 16.0),
        "xl" => (12.0, 24.0),
        "xxl" => (16.0, 32.0),
        _ => return ShadowDef { color: "#00000000".into(), dx: 0.0, dy: 0.0, blur: 0.0, spread: 0.0 },
    };
    ShadowDef { color: "#0000001A".into(), dx: 0.0, dy, blur, spread: 0.0 }
}

fn default_mono() -> String {
    "JetBrains Mono".into()
}
fn default_radius_value() -> f32 {
    0.25
}
fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub font_primary: String,
    pub font_secondary: String,
    #[serde(default = "default_mono")]
    pub font_mono: String,
    pub light: Vec<(String, String)>,
    pub dark: Vec<(String, String)>,
    pub text_styles: Vec<(String, TextStyle)>,
    /// the design's spacing scale (xs, sm, md…); empty = the default scale
    #[serde(default)]
    pub spacing: Vec<(String, f32)>,
    /// the design's corner radius scale; empty = the default scale
    #[serde(default)]
    pub radii: Vec<(String, f32)>,
    /// the Corner Radius slider (0..1), the original's radius_scale
    #[serde(default = "default_radius_value")]
    pub radius_value: f32,
    /// the Text Size slider's multiplier (0.5x..2.0x)
    #[serde(default = "one")]
    pub text_scale: f32,
    /// shadow tokens none..xxl; empty = the default ones
    #[serde(default)]
    pub shadows: Vec<(String, ShadowDef)>,
}

/// The base scales the theme sliders multiply (measured on the original, MECHANICS.md §17).
pub const SPACING_BASE: &[(&str, f32)] = SPACING;

/// The word the original shows above the Spacing / Corner Radius slider for a value 0..1
/// (fifths: measured at 0, 0.125 ... 1 on both sliders).
pub fn step_label(v: f32, radius: bool) -> &'static str {
    let names = if radius { ["Sharp", "Subtle", "Default", "Rounded", "Pill"] } else { ["Compact", "Tight", "Default", "Relaxed", "Spacious"] };
    names[((v.clamp(0.0, 1.0) * 5.0) as usize).min(4)]
}

/// The Text Size slider's 0..1 position for a multiplier (0.5x at the left, 2.0x at the right).
pub fn text_slider_pos(scale: f32) -> f32 {
    ((scale - 0.5) / 1.5).clamp(0.0, 1.0)
}

pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)),
        8 => Some(Color32::from_rgba_unmultiplied(
            (v >> 24) as u8,
            (v >> 16) as u8,
            (v >> 8) as u8,
            v as u8,
        )),
        3 => {
            let r = ((v >> 8) & 0xF) as u8 * 17;
            let g = ((v >> 4) & 0xF) as u8 * 17;
            let b = (v & 0xF) as u8 * 17;
            Some(Color32::from_rgb(r, g, b))
        }
        _ => None,
    }
}

pub fn to_hex(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 {
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", r, g, b, a)
    }
}

impl Theme {
    /// The spacing scale in use (the design's own, else the default one).
    pub fn spacing_scale(&self) -> Vec<(String, f32)> {
        if self.spacing.is_empty() {
            SPACING.iter().map(|(k, v)| (k.to_string(), *v)).collect()
        } else {
            self.spacing.clone()
        }
    }

    /// The radius scale in use (the design's own, else the default one).
    pub fn radius_scale(&self) -> Vec<(String, f32)> {
        if self.radii.is_empty() {
            RADII.iter().map(|(k, v)| (k.to_string(), *v)).collect()
        } else {
            self.radii.clone()
        }
    }

    /// A shadow token (the design's own, else the default one).
    pub fn shadow(&self, name: &str) -> Shadow {
        let d = self.shadows.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_else(|| default_shadow(name));
        Shadow { color: parse_hex(&d.color).unwrap_or(Color32::TRANSPARENT), dx: d.dx, dy: d.dy, blur: d.blur, spread: d.spread }
    }

    pub fn shadow_def(&self, name: &str) -> ShadowDef {
        self.shadows.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_else(|| default_shadow(name))
    }

    pub fn set_shadow_def(&mut self, name: &str, def: ShadowDef) {
        if self.shadows.is_empty() {
            self.shadows = SHADOWS.iter().map(|k| (k.to_string(), default_shadow(k))).collect();
        }
        if let Some(e) = self.shadows.iter_mut().find(|(k, _)| k == name) {
            e.1 = def;
        } else {
            self.shadows.push((name.to_string(), def));
        }
    }

    /// The font family a text style's role names ("Source Sans 3").
    pub fn font_for(&self, role: FontRole) -> &str {
        match role {
            FontRole::Primary => &self.font_primary,
            FontRole::Secondary => &self.font_secondary,
            FontRole::Mono => &self.font_mono,
        }
    }

    pub fn font_mut(&mut self, role: FontRole) -> &mut String {
        match role {
            FontRole::Primary => &mut self.font_primary,
            FontRole::Secondary => &mut self.font_secondary,
            FontRole::Mono => &mut self.font_mono,
        }
    }

    /// The Spacing slider's position: the original reads it from the scale (md / 64; md 16 =
    /// 0.25 "Tight").
    pub fn spacing_value(&self) -> f32 {
        let md = self.spacing_scale().iter().find(|(k, _)| k == "md").map(|(_, v)| *v).unwrap_or(16.0);
        (md / 64.0).clamp(0.0, 1.0)
    }

    /// Moving the Spacing slider: every step is the base scale × 4 × value, rounded.
    pub fn set_spacing_value(&mut self, v: f32) {
        let m = 4.0 * v.clamp(0.0, 1.0);
        self.spacing = SPACING_BASE.iter().map(|(k, b)| (k.to_string(), (b * m).round())).collect();
    }

    /// Moving the Corner Radius slider: the base corners × 4 × value, rounded; "full" stays.
    pub fn set_radius_value(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        self.radius_value = v;
        self.radii = RADII.iter().map(|(k, b)| (k.to_string(), if *b >= 1000.0 { *b } else { (b * 4.0 * v).round() })).collect();
    }

    /// Moving the Text Size slider: every style's size × new / old multiplier, rounded.
    pub fn set_text_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.5, 2.0);
        let old = if self.text_scale > 0.0 { self.text_scale } else { 1.0 };
        for (_, t) in self.text_styles.iter_mut() {
            t.size = (t.size / old * scale).round().max(1.0);
        }
        self.text_scale = scale;
    }

    pub fn color(&self, token: &str, dark: bool) -> Option<Color32> {
        if token.is_empty() {
            return None;
        }
        if token.starts_with('#') {
            return parse_hex(token);
        }
        // "primary/10": a token at 10 % opacity (the original's opacityPercent)
        if let Some((base, pct)) = token.split_once('/') {
            let c = self.color(base, dark)?;
            let f = pct.trim().parse::<f32>().ok()?.clamp(0.0, 100.0) / 100.0;
            let [r, g, b, a] = c.to_srgba_unmultiplied();
            return Some(Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * f).round() as u8));
        }
        let set = if dark { &self.dark } else { &self.light };
        set.iter()
            .find(|(k, _)| k == token)
            .and_then(|(_, v)| parse_hex(v))
    }

    pub fn set_color(&mut self, token: &str, dark: bool, hex: String) {
        let set = if dark { &mut self.dark } else { &mut self.light };
        if let Some(e) = set.iter_mut().find(|(k, _)| k == token) {
            e.1 = hex;
        } else {
            set.push((token.to_string(), hex));
        }
    }

    pub fn text_style(&self, name: &str) -> TextStyle {
        self.text_styles
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| *v)
            .unwrap_or(TextStyle { size: 15.0, weight: 400, height: 1.5, font: FontRole::Primary })
    }

    pub fn set_text_style(&mut self, name: &str, ts: TextStyle) {
        if let Some(e) = self.text_styles.iter_mut().find(|(k, _)| k == name) {
            e.1 = ts;
        }
    }

    /// Shift every saturated colour's hue.
    #[allow(dead_code)]
    pub fn remix(&mut self, seed: u64) {
        let shift = ((seed % 360) as f32 + 47.0) % 360.0;
        for set in [&mut self.light, &mut self.dark] {
            for (_, v) in set.iter_mut() {
                if let Some(c) = parse_hex(v) {
                    let a = c.a();
                    let (h, s, l) = rgb_to_hsl(c);
                    if s > 0.18 {
                        let nc = hsl_to_rgb((h + shift) % 360.0, s, l);
                        let nc = Color32::from_rgba_unmultiplied(nc.r(), nc.g(), nc.b(), a);
                        *v = to_hex(nc);
                    }
                }
            }
        }
        self.ensure_readable();
    }

    /// Re-tint the brand colours to a hue (used by prompts such as "make it green").
    pub fn tint(&mut self, hue: f32) {
        for set in [&mut self.light, &mut self.dark] {
            for (k, v) in set.iter_mut() {
                if !(k.contains("primary") || k.contains("accent")) || k.contains("text") {
                    continue;
                }
                if let Some(c) = parse_hex(v) {
                    let a = c.a();
                    let (_, s, l) = rgb_to_hsl(c);
                    if s > 0.15 {
                        let nc = hsl_to_rgb(hue, s.max(0.55), l);
                        *v = to_hex(Color32::from_rgba_unmultiplied(nc.r(), nc.g(), nc.b(), a));
                    }
                }
            }
        }
        self.ensure_readable();
    }
}

/// Minimum text contrast the original asks for (sub_abd12c default: 4.5, WCAG AA).
pub const MIN_CONTRAST: f32 = 4.5;

/// Relative luminance as Flutter computes it (0.03928 / 12.92 / 1.055 / 2.4 and
/// 0.2126 / 0.7152 / 0.0722, all present in the original's constant pool).
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let x = v as f32 / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// Contrast ratio (Lmax + 0.05) / (Lmin + 0.05), as in sub_abd12c.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// First candidate whose contrast with `bg` reaches `min`, else the best one (sub_abd12c).
pub fn readable_on(bg: Color32, candidates: &[Color32], min: f32) -> Color32 {
    for c in candidates {
        if contrast(*c, bg) >= min {
            return *c;
        }
    }
    candidates
        .iter()
        .copied()
        .max_by(|a, b| contrast(*a, bg).partial_cmp(&contrast(*b, bg)).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap_or(Color32::BLACK)
}

impl Theme {
    /// Keep every "on_" colour readable on its base colour (contrast ≥ 4.5).
    pub fn ensure_readable(&mut self) {
        const PAIRS: &[(&str, &str)] = &[
            ("primary", "on_primary"),
            ("secondary", "on_secondary"),
            ("accent", "on_accent"),
            ("success", "on_success"),
            ("warning", "on_warning"),
            ("error", "on_error"),
            ("info", "on_info"),
            ("background", "on_background"),
            ("surface", "on_surface"),
        ];
        for dark in [false, true] {
            for (base, on) in PAIRS {
                let (Some(b), Some(cur)) = (self.color(base, dark), self.color(on, dark)) else { continue };
                if b.a() < 200 {
                    continue; // translucent bases depend on what is under them
                }
                let pick = readable_on(b, &[cur, Color32::WHITE, Color32::from_rgb(0x11, 0x11, 0x11)], MIN_CONTRAST);
                if pick != cur {
                    self.set_color(on, dark, to_hex(pick));
                }
            }
        }
    }
}

pub fn rgb_to_hsl(c: Color32) -> (f32, f32, f32) {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color32 {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    Color32::from_rgb(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// The original's 15 preset themes, in its list order ("Bold & Vibrant" ... "Nature &
/// Grounded"), with all their values (data/theme_presets.json, tools/theme_data.py).
pub fn presets() -> Vec<Theme> {
    thread_local! {
        static PRESETS: Vec<Theme> = serde_json::from_str(include_str!("../../../../module/design/data/theme_presets.json")).unwrap_or_default();
    }
    PRESETS.with(|p| p.clone())
}

/// Two themes say the same thing (the name aside): how the panel knows which preset is on.
pub fn same_values(a: &Theme, b: &Theme) -> bool {
    let mut x = a.clone();
    x.name = b.name.clone();
    x == *b
}

/// A theme saved by an earlier version of the rebuild: its made-up font names become real
/// fonts and the fields the original's theme has are filled in.
pub fn upgrade(t: &mut Theme) {
    for f in [&mut t.font_primary, &mut t.font_secondary] {
        let real = match f.as_str() {
            "" | "Sans" => "Inter",
            "Serif" => "Lora",
            "Mono" => "JetBrains Mono",
            "Rounded" => "Quicksand",
            _ => continue,
        };
        *f = real.to_string();
    }
    if t.font_mono.trim().is_empty() {
        t.font_mono = "JetBrains Mono".into();
    }
}

pub fn default_theme() -> Theme {
    presets().remove(0)
}

#[allow(dead_code)]
pub fn spacing_token(v: f32) -> Option<&'static str> {
    SPACING.iter().find(|(_, x)| (*x - v).abs() < 0.01).map(|(k, _)| *k)
}

/// Apply Build's compatible colour tokens and type styles to this Design theme.
pub fn apply_build_theme(theme: &Theme, source: crate::SharedTheme) -> Theme {
    let mut theme = theme.clone();
    theme.font_primary = source.body_font;
    theme.font_secondary = source.heading_font;
    let hex = |[r, g, b, a]: [u8; 4]| format!("#{r:02X}{g:02X}{b:02X}{a:02X}");
    for colour in source.colors {
        theme.set_color(&colour.name, false, hex(colour.light));
        theme.set_color(&colour.name, true, hex(colour.dark));
    }
    for style in source.text_styles {
        let mut value = theme.text_style(&style.name);
        value.size = style.size / theme.text_scale.max(0.5);
        value.weight = if style.bold { 600 } else { 400 };
        value.font = if style.heading_font { FontRole::Secondary } else { FontRole::Primary };
        if let Some((_, existing)) = theme.text_styles.iter_mut().find(|(name, _)| *name == style.name) {
            *existing = value;
        } else {
            theme.text_styles.push((style.name, value));
        }
    }
    theme
}
