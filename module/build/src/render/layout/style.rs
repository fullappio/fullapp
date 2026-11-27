//! The text style a `Text` gets in the exported app (decision 5 of 17/11): the theme's getter
//! (`GoogleFonts.<font>(color: primaryText, fontSize:, fontWeight: w600 | normal)`, codegen/theme.rs `theme_file`) with
//! the Text's own `.override(…)` (widgets/text.rs `text_style`), merged into the `DefaultTextStyle` above it — under
//! a Scaffold, its `Material`'s `bodyMedium` of Material 3 (material/typography.dart:2120, `englishLike` 2021):
//! `letterSpacing: 0.25, height: 1.43, leadingDistribution: even`, which the theme's styles inherit
//! (`inherit: true`). The export is unchanged; the canvas applies what it produces.

use super::build::BuildCx;
use super::text::{FontStyle, LeadingDistribution, Span, TextDecoration, TextShadow};
use crate::core::model::{ColorRef, WidgetProps};

/// Material 3 `bodyMedium` (the `DefaultTextStyle` of a `Material`): what a theme style doesn't set.
pub const M3_BODY_MEDIUM_LETTER_SPACING: f64 = 0.25;
pub const M3_BODY_MEDIUM_HEIGHT: f64 = 1.43;

/// What a theme style inherits from the `DefaultTextStyle` it lands in (the fields the theme's getters leave
/// unset): Material 3 `bodyMedium` under a `Material` (Text, a Badge's label), `labelLarge` in a button
/// (`ButtonStyleButton` gives its `Material` the `labelLarge` text style), nothing in a `RichText` (it doesn't merge
/// the `DefaultTextStyle`). The form widgets read theirs from their own defaults: a TextField's input is
/// `bodyLarge`, a ListTile's title `bodyLarge` and subtitle `bodyMedium`, a chip's label `labelLarge`… (step 6,
/// conception § 3.17). `size` is only used when the theme style has none (Flutter's default, 14, for `NOTHING`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Inherited {
    pub size: f64,
    pub letter_spacing: Option<f64>,
    pub height: Option<f64>,
    pub leading_distribution: Option<LeadingDistribution>,
}

/// A Material 3 style of Typography 2021 (`englishLike`): size, letter spacing, height, `leadingDistribution.even`.
const fn m3(size: f64, letter_spacing: f64, height: f64) -> Inherited {
    Inherited { size, letter_spacing: Some(letter_spacing), height: Some(height), leading_distribution: Some(LeadingDistribution::Even) }
}
pub const BODY_LARGE: Inherited = m3(16.0, 0.5, 1.5);
pub const BODY_SMALL: Inherited = m3(12.0, 0.4, 1.33);
pub const BODY_MEDIUM: Inherited = m3(14.0, M3_BODY_MEDIUM_LETTER_SPACING, M3_BODY_MEDIUM_HEIGHT);
pub const LABEL_LARGE: Inherited = m3(14.0, 0.1, 1.43);
pub const TITLE_MEDIUM: Inherited = m3(16.0, 0.15, 1.5);
pub const TITLE_SMALL: Inherited = m3(14.0, 0.1, 1.43);
pub const LABEL_SMALL: Inherited = m3(11.0, 0.5, 1.45);
pub const NOTHING: Inherited = Inherited { size: 14.0, letter_spacing: None, height: None, leading_distribution: None };

/// `colorScheme.onSurface` of `ThemeData()` (Material 3, seed 0xFF6750A4): the colour of its text theme
/// (`Typography.material2021(colorScheme:)`).
pub const M3_ON_SURFACE: u32 = 0xFF1D_1B20;

/// A plain `TextStyle(color:, fontSize:, fontWeight:)` of a package or a helper (no theme style), merged into the
/// `DefaultTextStyle` above it (`inherit`, Material 3's `bodyMedium` under a `Material`): `ThemeData()`'s family,
/// Roboto, and the inherited colour `colorScheme.onSurface` unless set.
pub fn material_span(text: String, inherit: Inherited, size: Option<f64>, weight: u16, color: Option<u32>) -> Span {
    Span {
        text,
        font_family: "Roboto".into(),
        font_size: size.unwrap_or(inherit.size),
        font_weight: weight,
        letter_spacing: inherit.letter_spacing,
        height: inherit.height,
        leading_distribution: inherit.leading_distribution,
        color: Some(color.unwrap_or(M3_ON_SURFACE)),
        ..Span::default()
    }
}

/// The resolved style of a Text's props, with its text, in the `DefaultTextStyle` it lands in (`cx.text_inherit`).
pub fn span(cx: &BuildCx, p: &WidgetProps, text: String) -> Span {
    span_in(cx, p, p.style(), text, cx.text_inherit)
}

/// The resolved style of `context.appTextStyles.<style>.override(…)` written from `p` (the Text's override:
/// colour, size, weight, family, italic, decorations, letter spacing, line height, shadows), merged into `inherited`.
pub fn span_in(cx: &BuildCx, p: &WidgetProps, style: &str, text: String, inherited: Inherited) -> Span {
    let theme = &cx.project.theme;
    let st = theme.style(style);
    let b = p.button();
    let family = if !b.font_family.is_empty() {
        b.font_family.clone()
    } else if st.heading_font {
        theme.heading_font.clone()
    } else {
        theme.body_font.clone()
    };
    let font_size = if p.font_size() > 0.0 { p.font_size() as f64 } else { st.size as f64 };
    // `fontWeight: FontWeight.w600` for Bold, the weight set (0 = the style's), else the style's own.
    let font_weight = if p.bold() {
        600
    } else if b.font_weight != 400 && b.font_weight != 0 {
        b.font_weight
    } else if p.spec.contains_key("weight_regular") {
        // Written lighter than a bold theme style (an import's w400 on Display Small: VocoStar's FAQ).
        400
    } else if st.bold {
        600
    } else {
        400
    };
    let (color, gradient) = match p.text_gradient() {
        Some(g) => (None, Some(g.colors.iter().map(|c| cx.color(c)).collect())),
        None if *p.color() != ColorRef::None => (Some(cx.color(p.color())), None),
        None => (Some(cx.theme_color("Primary Text")), None),
    };
    Span {
        text,
        font_family: family,
        font_family_fallback: Vec::new(),
        font_size,
        font_weight,
        font_style: if p.italic() { FontStyle::Italic } else { FontStyle::Normal },
        letter_spacing: if b.letter_spacing != 0.0 { Some(b.letter_spacing as f64) } else { inherited.letter_spacing },
        word_spacing: None,
        height: if b.line_height > 0.0 { Some(b.line_height as f64) } else { inherited.height },
        leading_distribution: inherited.leading_distribution,
        color,
        gradient,
        decoration: TextDecoration { underline: p.underline(), line_through: b.strikethrough, ..TextDecoration::default() },
        shadows: b
            .text_shadows
            .iter()
            .enumerate()
            // Each shadow's own colour (the Text's Shadows › Color), else black at 25 %.
            .map(|(i, s)| TextShadow { color: b.text_shadow_colors.get(i).filter(|c| **c != ColorRef::None).map(|c| cx.color(c)).unwrap_or(0x4000_0000), dx: s[0] as f64, dy: s[1] as f64, blur_radius: s[2] as f64 })
            .collect(),
    }
}

/// The overrides of `context.appTextStyles.<style>.override(…)` (0 / empty / `None` = the style's own).
#[derive(Clone, Default, Debug)]
pub struct Overrides {
    pub color: Option<u32>,
    pub size: f64,
    pub weight: u16,
    pub family: String,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub letter_spacing: f64,
    pub height: f64,
    pub shadows: Vec<[f32; 3]>,
}

/// A theme style with its overrides, merged into the `DefaultTextStyle` above it (`inherit`).
pub fn theme_span(cx: &BuildCx, style: &str, text: String, o: &Overrides, inherit: Inherited) -> Span {
    let theme = &cx.project.theme;
    let st = theme.style(style);
    let family = if !o.family.is_empty() && !matches!(o.family.as_str(), "Primary Family" | "Secondary Family") {
        o.family.clone()
    } else if st.heading_font {
        theme.heading_font.clone()
    } else {
        theme.body_font.clone()
    };
    let weight = if o.weight != 0 { o.weight } else if st.bold { 600 } else { 400 };
    Span {
        text,
        font_family: family,
        font_family_fallback: Vec::new(),
        font_size: if o.size > 0.0 { o.size } else if st.size > 0.0 { st.size as f64 } else { inherit.size },
        font_weight: weight,
        font_style: if o.italic { FontStyle::Italic } else { FontStyle::Normal },
        letter_spacing: if o.letter_spacing != 0.0 { Some(o.letter_spacing) } else { inherit.letter_spacing },
        word_spacing: None,
        height: if o.height > 0.0 { Some(o.height) } else { inherit.height },
        leading_distribution: inherit.leading_distribution,
        color: Some(o.color.unwrap_or_else(|| cx.theme_color("Primary Text"))),
        gradient: None,
        decoration: TextDecoration { underline: o.underline, line_through: o.strike, ..TextDecoration::default() },
        shadows: o.shadows.iter().map(|s| TextShadow { color: 0x4000_0000, dx: s[0] as f64, dy: s[1] as f64, blur_radius: s[2] as f64 }).collect(),
    }
}

/// A `TextLook` (the tiles' Title and Subtitle, `Gen::bound_look`) as a span.
pub fn look_span(cx: &BuildCx, look: &crate::core::model::TextLook, text: String, inherit: Inherited) -> Span {
    let o = Overrides {
        color: (look.color != ColorRef::None).then(|| cx.color(&look.color)),
        size: look.size as f64,
        weight: look.weight,
        family: look.family.clone(),
        italic: look.italic,
        underline: look.underline,
        strike: look.strike,
        letter_spacing: look.letter_spacing as f64,
        height: look.line_height as f64,
        shadows: look.shadows.clone(),
    };
    theme_span(cx, &look.style, text, &o, inherit)
}

/// A colour of the exported Dart: `context.appColors.<name>` (crate::export::codegen::theme_color), `Color(0xAARRGGBB)`, `Colors.transparent`,
/// `Colors.white`, `Colors.black`; `None` for anything else (a variable).
pub fn dart_color(cx: &BuildCx, v: &str) -> Option<u32> {
    let v = v.trim();
    if let Some(name) = v.strip_prefix(&crate::export::codegen::theme_color("")) {
        let c = cx.project.theme.colors.iter().find(|c| crate::export::codegen::camel(&c.name) == name)?;
        return Some(super::build::argb(if cx.dark { c.dark } else { c.light }));
    }
    if let Some(hex) = v.strip_prefix("Color(0x").and_then(|h| h.strip_suffix(')')) {
        return u32::from_str_radix(hex, 16).ok();
    }
    match v {
        "Colors.transparent" => Some(0),
        "Colors.white" => Some(0xFFFF_FFFF),
        "Colors.black" => Some(0xFF00_0000),
        _ => None,
    }
}

/// Splits `a: x, b: f(y, z)` at its top-level commas into `(name, value)` pairs.
pub fn dart_args(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut push = |part: &str| {
        if let Some((k, v)) = part.split_once(':') {
            out.push((k.trim().to_string(), v.trim().to_string()));
        }
    };
    for (i, ch) in s.char_indices() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(ch),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => {
                push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    push(&s[start..]);
    out
}

/// The span of a text style as the export writes it (`context.appTextStyles.bodyMedium.override(color: …,
/// fontSize: 16.0, …)`, from `Gen::text_style_code`, `Gen::spec_style`…), merged into `inherit`: the canvas reads
/// the very style the widget's `code()` writes. An argument from a variable keeps the style's own value.
pub fn dart_span(cx: &BuildCx, expr: &str, text: String, inherit: Inherited) -> Span {
    let expr = expr.trim();
    let rest = expr.strip_prefix(&crate::export::codegen::style("")).unwrap_or("bodyMedium");
    let (name, args) = match rest.find(".override(") {
        Some(i) => (&rest[..i], rest[i + ".override(".len()..].strip_suffix(')').unwrap_or("")),
        None => (rest, ""),
    };
    let style = cx.project.theme.styles.iter().find(|s| crate::export::codegen::camel(&s.name) == name).map(|s| s.name.clone()).unwrap_or_else(|| "Body Medium".into());
    let mut o = Overrides::default();
    for (k, v) in dart_args(args) {
        let num = || v.trim_end_matches(".toDouble()").parse::<f64>().unwrap_or(0.0);
        match k.as_str() {
            "color" => o.color = dart_color(cx, &v),
            "fontSize" => o.size = num(),
            "fontWeight" => o.weight = v.strip_prefix("FontWeight.w").and_then(|w| w.parse().ok()).unwrap_or(if v == "FontWeight.bold" { 700 } else { 0 }),
            "fontFamily" => o.family = v.trim_matches('\'').to_string(),
            "fontStyle" => o.italic = v == "FontStyle.italic",
            "letterSpacing" => o.letter_spacing = num(),
            "lineHeight" => o.height = num(),
            "decoration" => {
                o.underline = v.contains("underline");
                o.strike = v.contains("lineThrough");
            }
            _ => {}
        }
    }
    theme_span(cx, &style, text, &o, inherit)
}
