use super::*;

pub fn theme_file(project: &Project) -> CodeFile {
    let n = &Names::STANDARD;
    let mut t = String::from("import 'package:flutter/material.dart';\nimport 'package:google_fonts/google_fonts.dart';\n\n");
    standard_theme(project, &mut t);
    t.push_str("/// The Google Fonts families by the name google_fonts gives their fonts ('InterTight' for 'Inter Tight').\nfinal Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};\n\n");
    t.push_str("/// A text style changed (`context.appTextStyles.bodyMedium.override(color: …, fontSize: 16)`): `copyWith`, and a\n/// Google font of another weight, style or family loaded through google_fonts (a Google font holds one weight and\n/// style: `copyWith(fontWeight: FontWeight.w600)` alone would keep drawing the regular one).\n");
    t.push_str("extension TextStyleHelper on TextStyle {\n  TextStyle override({TextStyle? font, Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, String? package, bool useGoogleFonts = true}) {\n    // A font given as a style (`font: GoogleFonts.inter(…)`): that style with these values.\n    if (font != null) return font.copyWith(color: color ?? this.color, fontSize: fontSize ?? this.fontSize, fontWeight: fontWeight ?? this.fontWeight, fontStyle: fontStyle ?? this.fontStyle, decoration: decoration ?? this.decoration, letterSpacing: letterSpacing ?? this.letterSpacing, height: lineHeight ?? height, shadows: shadows ?? this.shadows);\n    final style = copyWith(color: color, fontFamily: fontFamily, package: package, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);\n    // A Google font holds one weight and style ('Inter_regular', 'InterTight_600'): another weight, style or family\n    // is loaded through google_fonts.\n    if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;\n    final current = this.fontFamily ?? '';\n    final variant = current.lastIndexOf('_');\n    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);\n    return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;\n  }\n}\n");
    CodeFile { path: format!("lib/{}", n.support(n.theme_file)), text: t }
}

fn style_font<'a>(project: &'a Project, s: &TextStyleDef) -> &'a str {
    if s.heading_font { &project.theme.heading_font } else { &project.theme.body_font }
}

fn standard_theme(project: &Project, t: &mut String) {
    let th = &project.theme;
    let n = &Names::STANDARD;
    let colors: Vec<String> = th.colors.iter().map(|c| camel(&c.name)).collect();
    let styles: Vec<String> = th.styles.iter().map(|s| camel(&s.name)).collect();
    let color_collides = colors.iter().any(|c| c == "light" || c == "dark");
    let (colors_light, colors_dark) = if color_collides { ("lightTheme", "darkTheme") } else { ("light", "dark") };
    let style_collides = styles.iter().any(|s| s == "light" || s == "dark");
    let (styles_light, styles_dark) = if style_collides { ("lightTheme", "darkTheme") } else { ("light", "dark") };
    t.push_str(&format!("/// The app's light and dark themes (Theme in the editor), given to MaterialApp in main.dart.\n///\n/// Material's colour scheme and text theme are Flutter's defaults, which the Material widgets use where the app\n/// sets no colour or style of its own. The project's colours and text styles are theme extensions, read from the\n/// theme of the mode the app is in: `context.appColors.primary`, `context.appTextStyles.bodyMedium`.\nabstract final class {theme} {{\n", theme = n.theme));
    for (mode, brightness, dark, c_const, s_const) in [("light", "light", false, colors_light, styles_light), ("dark", "dark", true, colors_dark, styles_dark)] {
        let scrollbar = scrollbar_theme(project, dark).map(|s| format!("scrollbarTheme: {s}, ")).unwrap_or_default();
        let ext = if styles.is_empty() { format!("[AppColors.{c_const}]") } else { format!("[AppColors.{c_const}, AppTextStyles.{s_const}]") };
        t.push_str(&format!("  static ThemeData get {mode} => ThemeData(brightness: Brightness.{brightness}, {scrollbar}extensions: {ext});\n"));
    }
    t.push_str("}\n\n");
    t.push_str("/// The project's colours and text styles in the theme around a widget.\nextension AppThemeContext on BuildContext {\n  /// The project's colours (Theme › Colors) in the app's mode: `context.appColors.primary`.\n  AppColors get appColors => Theme.of(this).extension<AppColors>()!;\n");
    if !styles.is_empty() {
        t.push_str("\n  /// The project's text styles (Theme › Typography) in the app's mode: `context.appTextStyles.bodyMedium`.\n  AppTextStyles get appTextStyles => Theme.of(this).extension<AppTextStyles>()!;\n");
    }
    t.push_str("}\n\n");
    t.push_str("/// The project's colours (Theme › Colors), light and dark: `context.appColors.primary`.\n@immutable\nclass AppColors extends ThemeExtension<AppColors> {\n");
    if colors.is_empty() {
        t.push_str("  const AppColors();\n\n  static const light = AppColors();\n  static const dark = AppColors();\n\n  @override\n  AppColors copyWith() => this;\n\n  @override\n  AppColors lerp(AppColors? other, double t) => this;\n}\n\n");
    } else {
        t.push_str(&format!("  const AppColors({{\n{}  }});\n\n", colors.iter().map(|c| format!("    required this.{c},\n")).collect::<String>()));
        for c in &colors { t.push_str(&format!("  final Color {c};\n")); }
        for (mode, dark) in [(colors_light, false), (colors_dark, true)] {
            t.push_str(&format!("\n  static const {mode} = AppColors(\n"));
            for (c, color) in colors.iter().zip(&th.colors) {
                t.push_str(&format!("    {c}: {},\n", hex(if dark { color.dark } else { color.light })));
            }
            t.push_str("  );\n");
        }
        t.push_str(&format!("\n  @override\n  AppColors copyWith({{{}}}) => AppColors(\n{}      );\n", colors.iter().map(|c| format!("Color? {c}")).collect::<Vec<_>>().join(", "), colors.iter().map(|c| format!("        {c}: {c} ?? this.{c},\n")).collect::<String>()));
        t.push_str(&format!("\n  @override\n  AppColors lerp(AppColors? other, double t) {{\n    if (other is! AppColors) return this;\n    return AppColors(\n{}    );\n  }}\n}}\n\n", colors.iter().map(|c| format!("      {c}: Color.lerp({c}, other.{c}, t)!,\n")).collect::<String>()));
    }
    if styles.is_empty() { return; }
    let primary_text = if colors.iter().any(|c| c == "primaryText") { "colors.primaryText" } else { "null" };
    t.push_str(&format!("/// The project's text styles (Theme › Typography), in the Primary Text of the app's mode:\n/// `context.appTextStyles.bodyMedium`.\n@immutable\nclass AppTextStyles extends ThemeExtension<AppTextStyles> {{\n  const AppTextStyles({{\n{}  }});\n\n", styles.iter().map(|s| format!("    required this.{s},\n")).collect::<String>()));
    for s in &styles { t.push_str(&format!("  final TextStyle {s};\n")); }
    t.push_str("\n  /// The styles in the colours of a mode.\n  factory AppTextStyles.inColors(AppColors colors) => AppTextStyles(\n");
    for (name, s) in styles.iter().zip(&th.styles) {
        let font = style_font(project, s);
        let weight = if s.bold { "w600" } else { "normal" };
        if crate::render::text_engine::fonts::google_family(font).is_some() || font.is_empty() {
            let method = crate::render::text_engine::fonts::google_family(font).map(|f| f.method.to_string()).unwrap_or_else(|| camel(font));
            t.push_str(&format!("        {name}: GoogleFonts.{method}(color: {primary_text}, fontSize: {:.1}, fontWeight: FontWeight.{weight}),\n", s.size));
        } else {
            t.push_str(&format!("        {name}: TextStyle(fontFamily: {}, color: {primary_text}, fontSize: {:.1}, fontWeight: FontWeight.{weight}),\n", serde_json::to_string(font).unwrap_or_default().replace('"', "'"), s.size));
        }
    }
    t.push_str(&format!("      );\n\n  static final {styles_light} = AppTextStyles.inColors(AppColors.{colors_light});\n  static final {styles_dark} = AppTextStyles.inColors(AppColors.{colors_dark});\n"));
    t.push_str(&format!("\n  @override\n  AppTextStyles copyWith({{{}}}) => AppTextStyles(\n{}      );\n", styles.iter().map(|s| format!("TextStyle? {s}")).collect::<Vec<_>>().join(", "), styles.iter().map(|s| format!("        {s}: {s} ?? this.{s},\n")).collect::<String>()));
    t.push_str(&format!("\n  @override\n  AppTextStyles lerp(AppTextStyles? other, double t) {{\n    if (other is! AppTextStyles) return this;\n    return AppTextStyles(\n{}    );\n  }}\n}}\n\n", styles.iter().map(|s| format!("      {s}: TextStyle.lerp({s}, other.{s}, t)!,\n")).collect::<String>()));
}

pub const COLORS_GETTER: &str = "appColors";
pub const STYLES_GETTER: &str = "appTextStyles";

pub fn standard_theme_by_name(project: &Project) -> String {
    let th = &project.theme;
    let n = &Names::STANDARD;
    let mut t = format!("/// The project's colours and text styles by their names in the editor (`{theme}Names.of(context).primaryText`),\n/// for code that keeps the theme in a variable or reads a style's font. The app's code reads `context.appColors`\n/// and `context.appTextStyles`.\nclass {theme}Names {{\n  {theme}Names.of(BuildContext context) : _context = context;\n  final BuildContext _context;\n\n", theme = n.theme);
    for c in &th.colors { t.push_str(&format!("  Color get {c} => _context.appColors.{c};\n", c = camel(&c.name))); }
    for s in &th.styles {
        t.push_str(&format!("  TextStyle get {c} => _context.appTextStyles.{c};\n  String get {c}Family => '{}';\n", style_font(project, s).replace('\'', ""), c = camel(&s.name)));
    }
    let own: Vec<String> = th.colors.iter().map(|c| camel(&c.name)).chain(th.styles.iter().map(|s| camel(&s.name))).collect();
    for (old, now) in [("title1", "Display Small"), ("title2", "Headline Medium"), ("title3", "Headline Small"), ("subtitle1", "Title Large"), ("subtitle2", "Title Medium"), ("bodyText1", "Body Medium"), ("bodyText2", "Body Small")] {
        if own.iter().any(|o| o == old) || !th.styles.iter().any(|s| s.name == now) { continue; }
        t.push_str(&format!("  TextStyle get {old} => {now};\n  String get {old}Family => {now}Family;\n", now = camel(now)));
    }
    for (old, now) in [("primaryColor", "Primary"), ("secondaryColor", "Secondary"), ("tertiaryColor", "Tertiary")] {
        if own.iter().any(|o| o == old) || !th.colors.iter().any(|c| c.name == now) { continue; }
        t.push_str(&format!("  Color get {old} => {};\n", camel(now)));
    }
    t.push_str("}\n");
    t
}

pub fn scrollbar_theme(project: &Project, dark: bool) -> Option<String> {
    let get = |k: &str| crate::core::project_setting::theme::scrollbar(k).get(project);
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
