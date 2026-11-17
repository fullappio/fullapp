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

/// The resolved style of a Text's props, with its text.
pub fn span(cx: &BuildCx, p: &Props, text: String) -> Span {
    let theme = &cx.project.theme;
    let st = theme.style(&p.style);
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
        letter_spacing: Some(if b.letter_spacing != 0.0 { b.letter_spacing as f64 } else { M3_BODY_MEDIUM_LETTER_SPACING }),
        word_spacing: None,
        height: Some(if b.line_height > 0.0 { b.line_height as f64 } else { M3_BODY_MEDIUM_HEIGHT }),
        leading_distribution: Some(LeadingDistribution::Even),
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
