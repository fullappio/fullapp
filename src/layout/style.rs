//! The text style a `Text` gets in the exported app (decision 5 of 17/11): the theme's getter
//! (`GoogleFonts.<font>(color: primaryText, fontSize:, fontWeight: w600 | normal)`, codegen.rs `theme_file`) with
//! the Text's own `.override(…)` (widgets/text.rs `text_style`), merged into the `DefaultTextStyle` above it — under
//! a Scaffold, its `Material`'s `bodyMedium` of Material 3 (material/typography.dart:2120, `englishLike` 2021):
//! `letterSpacing: 0.25, height: 1.43, leadingDistribution: even`, which the theme's styles inherit
//! (`inherit: true`). The export is unchanged; the canvas applies what it produces.

use super::build::BuildCx;
use super::text::{FontStyle, LeadingDistribution, Span, TextDecoration, TextShadow};
use crate::model::{ColorRef, Props};

/// Material 3 `bodyMedium` (the `DefaultTextStyle` of a `Material`): what a theme style doesn't set.
pub const M3_BODY_MEDIUM_LETTER_SPACING: f64 = 0.25;
pub const M3_BODY_MEDIUM_HEIGHT: f64 = 1.43;

/// What a theme style inherits from the `DefaultTextStyle` it lands in (the fields the theme's getters leave
/// unset): Material 3 `bodyMedium` under a `Material` (Text, a Badge's label), `labelLarge` in a button
/// (`ButtonStyleButton` gives its `Material` the `labelLarge` text style), nothing in a `RichText` (it doesn't merge
/// the `DefaultTextStyle`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Inherited {
    pub letter_spacing: Option<f64>,
    pub height: Option<f64>,
    pub leading_distribution: Option<LeadingDistribution>,
}

pub const BODY_MEDIUM: Inherited =
    Inherited { letter_spacing: Some(M3_BODY_MEDIUM_LETTER_SPACING), height: Some(M3_BODY_MEDIUM_HEIGHT), leading_distribution: Some(LeadingDistribution::Even) };
/// Material 3 `labelLarge` (typography.dart `englishLike2021`): `letterSpacing: 0.1, height: 1.43`.
pub const LABEL_LARGE: Inherited = Inherited { letter_spacing: Some(0.1), height: Some(1.43), leading_distribution: Some(LeadingDistribution::Even) };
pub const NOTHING: Inherited = Inherited { letter_spacing: None, height: None, leading_distribution: None };

/// The resolved style of a Text's props, with its text.
pub fn span(cx: &BuildCx, p: &Props, text: String) -> Span {
    span_in(cx, p, &p.style, text, BODY_MEDIUM)
}

/// The resolved style of `FlutterFlowTheme.of(context).<style>.override(…)` written from `p` (the Text's override:
/// colour, size, weight, family, italic, decorations, letter spacing, line height, shadows), merged into `inherited`.
pub fn span_in(cx: &BuildCx, p: &Props, style: &str, text: String, inherited: Inherited) -> Span {
    let theme = &cx.project.theme;
    let st = theme.style(style);
    let b = &p.button;
    let family = if !b.font_family.is_empty() {
        b.font_family.clone()
    } else if st.heading_font {
        theme.heading_font.clone()
    } else {
        theme.body_font.clone()
    };
    let font_size = if p.font_size > 0.0 { p.font_size as f64 } else { st.size as f64 };
    // `fontWeight: FontWeight.w600` for Bold, the weight set (0 = the style's), else the style's own.
    let font_weight = if p.bold {
        600
    } else if b.font_weight != 400 && b.font_weight != 0 {
        b.font_weight
    } else if st.bold {
        600
    } else {
        400
    };
    let (color, gradient) = match &p.text_gradient {
        Some(g) => (None, Some(g.colors.iter().map(|c| cx.color(c)).collect())),
        None if p.color != ColorRef::None => (Some(cx.color(&p.color)), None),
        None => (Some(cx.theme_color("Primary Text")), None),
    };
    Span {
        text,
        font_family: family,
        font_family_fallback: Vec::new(),
        font_size,
        font_weight,
        font_style: if p.italic { FontStyle::Italic } else { FontStyle::Normal },
        letter_spacing: if b.letter_spacing != 0.0 { Some(b.letter_spacing as f64) } else { inherited.letter_spacing },
        word_spacing: None,
        height: if b.line_height > 0.0 { Some(b.line_height as f64) } else { inherited.height },
        leading_distribution: inherited.leading_distribution,
        color,
        gradient,
        decoration: TextDecoration { underline: p.underline, line_through: b.strikethrough, ..TextDecoration::default() },
        shadows: b
            .text_shadows
            .iter()
            .map(|s| TextShadow { color: 0x4000_0000, dx: s[0] as f64, dy: s[1] as f64, blur_radius: s[2] as f64 })
            .collect(),
    }
}
