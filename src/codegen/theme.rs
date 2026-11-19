//! `lib/flutter_flow/flutter_flow_theme.dart`: the theme's colours, text styles and fonts, light and dark.

use super::*;

pub fn theme_file(project: &Project) -> CodeFile {
    let th = &project.theme;
    let n = Names::of(project);
    let mut t = String::from("import 'package:flutter/material.dart';\nimport 'package:google_fonts/google_fonts.dart';\n\n");
    t.push_str(&format!("abstract class {theme} {{\n  static {theme} of(BuildContext context) =>\n      Theme.of(context).brightness == Brightness.dark ? DarkModeTheme() : LightModeTheme();\n\n", theme = n.theme));
    for c in &th.colors {
        t.push_str(&format!("  late Color {};\n", camel(&c.name)));
    }
    t.push('\n');
    for s in &th.styles {
        t.push_str(&format!(
            "  TextStyle get {} => GoogleFonts.{}(color: primaryText, fontSize: {:.1}, fontWeight: FontWeight.{});\n",
            camel(&s.name),
            camel(if s.heading_font { &th.heading_font } else { &th.body_font }),
            s.size,
            if s.bold { "w600" } else { "normal" }
        ));
        // FlutterFlow's theme also names each style's font (custom code reads bodyMediumFamily).
        t.push_str(&format!("  String get {}Family => '{}';\n", camel(&s.name), (if s.heading_font { &th.heading_font } else { &th.body_font }).replace('\'', "")));
    }
    t.push_str("}\n\n");
    for (cls, dark) in [("LightModeTheme", false), ("DarkModeTheme", true)] {
        t.push_str(&format!("class {cls} extends {} {{\n", n.theme));
        for c in &th.colors {
            t.push_str(&format!("  late Color {} = const {};\n", camel(&c.name), hex(if dark { c.dark } else { c.light })));
        }
        t.push_str("}\n\n");
    }
    // google_fonts names a font after its one weight and style (GoogleFonts.inter() is 'Inter_regular', only Inter
    // Regular): a copyWith of another weight keeps that font and draws Regular. A new weight, style or Google family
    // goes back through google_fonts, which loads the matching font (FlutterFlow passes `font: GoogleFonts.inter(…)`).
    t.push_str("/// The Google Fonts families by the name google_fonts gives their fonts ('InterTight' for 'Inter Tight').\nfinal Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};\n\n");
    t.push_str("extension TextStyleHelper on TextStyle {\n  TextStyle override({Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, bool useGoogleFonts = true}) {\n    final style = copyWith(color: color, fontFamily: fontFamily, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);\n    // A Google font holds one weight and style ('Inter_regular', 'InterTight_600'): another weight, style or family\n    // is loaded through google_fonts.\n    if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;\n    final current = this.fontFamily ?? '';\n    final variant = current.lastIndexOf('_');\n    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);\n    return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;\n  }\n}\n");
    CodeFile { path: format!("lib/{}", n.support(n.theme_file)), text: t }
}

/// Theme › Scrollbar as ScrollbarThemeData (None when nothing is set); a theme colour is written in
/// the mode's own value.
pub(super) fn scrollbar_theme(project: &Project, dark: bool) -> Option<String> {
    let get = |k: &str| crate::settings::get(project, &format!("theme.scrollbar.{k}"), "");
    let keys = ["thumb", "thickness", "radius", "min_thumb", "main_margin", "cross_margin", "always", "interactive"];
    if keys.iter().all(|k| get(k).is_empty() || get(k) == "false") { return None; }
    let mut parts = Vec::new();
    let thumb = get("thumb");
    if let Some(c) = project.theme.colors.iter().find(|c| c.name == thumb) {
        parts.push(format!("thumbColor: WidgetStatePropertyAll({})", hex(if dark { c.dark } else { c.light })));
    }
    let number = |k: &str| get(k).trim().parse::<f64>().ok().filter(|v| v.is_finite());
    if let Some(v) = number("thickness") { parts.push(format!("thickness: WidgetStatePropertyAll({v:?})")); }
    if let Some(v) = number("radius") { parts.push(format!("radius: Radius.circular({v:?})")); }
    if let Some(v) = number("min_thumb") { parts.push(format!("minThumbLength: {v:?}")); }
    if let Some(v) = number("main_margin") { parts.push(format!("mainAxisMargin: {v:?}")); }
    if let Some(v) = number("cross_margin") { parts.push(format!("crossAxisMargin: {v:?}")); }
    if get("always") == "true" { parts.push("thumbVisibility: WidgetStatePropertyAll(true)".into()); }
    if get("interactive") == "true" { parts.push("interactive: true".into()); }
    Some(format!("ScrollbarThemeData({})", parts.join(", ")))
}

pub(super) fn hex(c: [u8; 4]) -> String {
    format!("Color(0x{:02X}{:02X}{:02X}{:02X})", c[3], c[0], c[1], c[2])
}
